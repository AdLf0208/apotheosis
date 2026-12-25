//! Apotheosis for Horizon — the sized gear-upgrade smithing family.
//!
//! The pure rules live in [`runtime`]; [`smithing`] is the glue to the pin's hooks.
use mod_api::{
    DataLoadContext, Hooks, PlayerInventoryChangedEvent, PrepareSmithingResultEvent,
    RecipePropertyAddition, RecipePropertySetsEvent, ServerHost,
};

pub mod runtime;
mod smithing;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Let the smithing table accept the upgrade templates, bases and additions.
    fn recipe_property_sets(
        &self,
        _context: &dyn DataLoadContext,
        event: &mut RecipePropertySetsEvent<'_>,
    ) {
        let owned = |items: &[&'static str]| -> Vec<String> {
            items.iter().map(|item| (*item).to_owned()).collect()
        };
        event.additions.push(RecipePropertyAddition::new(
            "minecraft:smithing_template",
            owned(runtime::UPGRADE_TEMPLATES),
        ));
        event.additions.push(RecipePropertyAddition::new(
            "minecraft:smithing_base",
            owned(&runtime::upgrade_bases()),
        ));
        event.additions.push(RecipePropertyAddition::new(
            "minecraft:smithing_addition",
            owned(runtime::UPGRADE_ADDITION_ITEMS),
        ));
    }

    /// Supply the upgraded stack for one of the 27 carried sized upgrade recipes.
    fn prepare_smithing_result(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PrepareSmithingResultEvent<'_>,
    ) {
        smithing::prepare_smithing_result(host, event);
    }

    /// Charge the three extra additions when the upgraded result reaches the inventory.
    fn player_inventory_changed(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerInventoryChangedEvent<'_>,
    ) {
        smithing::player_inventory_changed(host, event);
    }
}
