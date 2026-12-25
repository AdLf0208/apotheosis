//! The glue between [`crate::runtime`]'s upgrade rules and the pin's hooks.
//!
//! `prepare_smithing_result` supplies the upgraded stack when the three station inputs
//! match a carried recipe and the player carries the remaining three additions; the
//! result is valid only while those three additions exist. The pin consumes exactly one
//! item from each station slot on take and its `menu_slot_take` hook does not reach the
//! hosting player of a singleplayer world, so `player_inventory_changed` (which does
//! fire for singleplayer, LAN guests and dedicated players) observes the upgraded result
//! arriving in the inventory and deducts the three extra additions then.
use std::sync::Mutex;

use mod_api::{
    Host, Identifier, ItemStack, PlayerInventoryChangedEvent, PlayerRef,
    PrepareSmithingResultEvent, ServerHost,
};

use crate::runtime::{self, AdditionTag, Offer, OfferDecision};

/// Offers prepared for players, keyed by player UUID, until their next inventory change.
static OFFERS: Mutex<Vec<(u128, Offer)>> = Mutex::new(Vec::new());

fn set_offer(player: u128, offer: Offer) {
    let mut offers = OFFERS.lock().expect("offer lock poisoned");
    offers.retain(|(id, _)| *id != player);
    offers.push((player, offer));
}

fn take_offer(player: u128) -> Option<Offer> {
    let mut offers = OFFERS.lock().expect("offer lock poisoned");
    let index = offers.iter().position(|(id, _)| *id == player)?;
    Some(offers.remove(index).1)
}

fn clear_offer(player: u128) {
    let mut offers = OFFERS.lock().expect("offer lock poisoned");
    offers.retain(|(id, _)| *id != player);
}

/// Whether `item` belongs to the convention tag of `tag` in the loaded world.
fn in_tag(host: &dyn Host, tag: AdditionTag, item: &str) -> bool {
    host.registry_entry("minecraft:item", item)
        .and_then(|entry| host.registry_entry_in_tag(&entry, tag.tag_id()))
        == Some(true)
}

/// Inventory rows as `(slot, item id, count)`, borrowing ids from `ids`.
fn inventory_rows<'a>(
    inventory: &[(u32, ItemStack)],
    ids: &'a [String],
) -> Vec<(u32, &'a str, u32)> {
    inventory
        .iter()
        .zip(ids)
        .map(|((slot, stack), id)| (*slot, id.as_str(), stack.count()))
        .collect()
}

/// Answer the smithing station's result slot for a carried sized upgrade recipe.
pub fn prepare_smithing_result(
    host: &mut dyn ServerHost,
    event: &mut PrepareSmithingResultEvent<'_>,
) {
    let player_uuid = event.player.uuid();
    let template = event.inputs.first().and_then(Option::as_ref);
    let base = event.inputs.get(1).and_then(Option::as_ref);
    let addition = event.inputs.get(2).and_then(Option::as_ref);
    let (Some(template), Some(base), Some(addition)) = (template, base, addition) else {
        // Taking the result empties all three station slots; any other missing
        // input is a cancel or a different recipe.
        if event.inputs.iter().all(Option::is_none) {
            return;
        }
        clear_offer(player_uuid);
        return;
    };
    let template_id = template.item().id(host);
    let base_id = base.item().id(host);
    let addition_id = addition.item().id(host);
    let Some(rule) = runtime::rule_for(&template_id, &base_id) else {
        clear_offer(player_uuid);
        return;
    };
    // A template/base pair of one of our rules never falls back to another result.
    // The station's addition slot holds one addition; the other three are drawn from
    // the player's inventory on take (the engine consumes exactly one per station slot).
    if addition.count() != 1 || !in_tag(host, rule.addition, &addition_id) {
        clear_offer(player_uuid);
        *event.result = None;
        return;
    }
    let Some(inventory) = event.player.inventory_slots(host) else {
        return;
    };
    let ids: Vec<String> = inventory
        .iter()
        .map(|(_, stack)| stack.item().id(host))
        .collect();
    let rows = inventory_rows(&inventory, &ids);
    let charge = runtime::plan_extra_consumption(
        &rows,
        rule.addition,
        runtime::EXTRA_FROM_INVENTORY,
        |tag, item| in_tag(host, tag, item),
    );
    if charge.is_none() {
        clear_offer(player_uuid);
        *event.result = None;
        return;
    }
    let Some(key) = Identifier::parse(rule.result)
        .ok()
        .and_then(|id| host.item_key(&id))
    else {
        *event.result = None;
        return;
    };
    let Some(mut result) = ItemStack::new(key, 1) else {
        return;
    };
    // SizedUpgradeRecipe extends SmithingTransformRecipe: the base's components
    // (damage, enchantments, custom name) survive the item replacement.
    if let Some(components) = base.components()
        && result.apply_components(components.as_nbt()).is_err()
    {
        return;
    }
    let totals: Vec<(&str, u32)> = rows.iter().map(|(_, id, count)| (*id, *count)).collect();
    let offer = Offer {
        result_id: rule.result.to_owned(),
        tag: rule.addition,
        template_id: rule.template,
        base_id: rule.base,
        result_count: runtime::item_total(&totals, rule.result),
        template_count: runtime::item_total(&totals, rule.template),
        base_count: runtime::item_total(&totals, rule.base),
    };
    set_offer(player_uuid, offer);
    *event.result = Some(result);
}

/// Observe the upgraded result arriving in a player's inventory and charge the three
/// extra additions the station take did not consume.
pub fn player_inventory_changed(
    host: &mut dyn ServerHost,
    event: &mut PlayerInventoryChangedEvent<'_>,
) {
    let Some(offer) = take_offer(event.player) else {
        return;
    };
    let Some(player) = host.player(event.player) else {
        set_offer(event.player, offer);
        return;
    };
    let Some(inventory) = player.inventory_slots(host) else {
        set_offer(event.player, offer);
        return;
    };
    let ids: Vec<String> = inventory
        .iter()
        .map(|(_, stack)| stack.item().id(host))
        .collect();
    let rows = inventory_rows(&inventory, &ids);
    let totals: Vec<(&str, u32)> = rows.iter().map(|(_, id, count)| (*id, *count)).collect();
    match runtime::offer_decision(&offer, &totals) {
        OfferDecision::Keep => set_offer(event.player, offer),
        OfferDecision::Clear => {}
        OfferDecision::Charge => charge_extra(host, player, &offer, &inventory, &rows),
    }
}

fn charge_extra(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    offer: &Offer,
    inventory: &[(u32, ItemStack)],
    rows: &[(u32, &str, u32)],
) {
    let Some(plan) = runtime::plan_extra_consumption(
        rows,
        offer.tag,
        runtime::EXTRA_FROM_INVENTORY,
        |tag, item| in_tag(host, tag, item),
    ) else {
        return;
    };
    for (slot, remain) in plan {
        let next = remain.and_then(|count| {
            inventory
                .iter()
                .find(|(s, _)| *s == slot)
                .and_then(|(_, stack)| stack.clone().shrink(stack.count() - count))
        });
        let _ = player.set_inventory_slot(host, slot, next);
    }
}
