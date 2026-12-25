//! Pure rules for Apotheosis's `apotheosis:sized_upgrade_recipe` smithing family.
//!
//! Every entry is read from `data/apotheosis/recipe/smithing/*.json` of
//! `Apotheosis-1.21.1-8.9.0.jar`. All 27 recipes use a `SizedIngredient` of count 4
//! and produce one result, so the rule table stores only template, base, tag and result.

/// The addition count declared by every `SizedIngredient` in the 27 jar recipes.
pub const UPGRADE_COUNT: u32 = 4;
/// How many additions the port draws from the player's inventory on top of the one
/// the engine consumes from the smithing station's addition slot.
pub const EXTRA_FROM_INVENTORY: u32 = UPGRADE_COUNT - 1;

pub const TEMPLATE_IRON: &str = "apotheosis:iron_upgrade_smithing_template";
pub const TEMPLATE_GOLD: &str = "apotheosis:gold_upgrade_smithing_template";
pub const TEMPLATE_DIAMOND: &str = "apotheosis:diamond_upgrade_smithing_template";

/// The three upgrade template item ids, in rule order.
pub const UPGRADE_TEMPLATES: &[&str] = &[TEMPLATE_IRON, TEMPLATE_GOLD, TEMPLATE_DIAMOND];

/// The concrete items of the three convention tags the station addition slot accepts.
pub const UPGRADE_ADDITION_ITEMS: &[&str] = &[
    "minecraft:iron_ingot",
    "minecraft:gold_ingot",
    "minecraft:diamond",
];

/// Every base item id the 27 rules use, in rule order without duplicates.
#[must_use]
pub fn upgrade_bases() -> Vec<&'static str> {
    let mut bases: Vec<&'static str> = Vec::new();
    for rule in UPGRADE_RULES {
        if !bases.contains(&rule.base) {
            bases.push(rule.base);
        }
    }
    bases
}

/// The convention tag an upgrade's four additions must belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdditionTag {
    Iron,
    Gold,
    Diamond,
}

impl AdditionTag {
    /// The Common tag id used by the jar's sized ingredients.
    #[must_use]
    pub const fn tag_id(self) -> &'static str {
        match self {
            Self::Iron => "c:ingots/iron",
            Self::Gold => "c:ingots/gold",
            Self::Diamond => "c:gems/diamond",
        }
    }
}

/// One carried `apotheosis:sized_upgrade_recipe`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpgradeRule {
    pub template: &'static str,
    pub base: &'static str,
    pub addition: AdditionTag,
    pub result: &'static str,
}

/// All 27 sized upgrade recipes from the jar, in jar path order.
pub const UPGRADE_RULES: &[UpgradeRule] = &[
    UpgradeRule {
        template: TEMPLATE_IRON,
        base: "minecraft:chainmail_boots",
        addition: AdditionTag::Iron,
        result: "minecraft:iron_boots",
    },
    UpgradeRule {
        template: TEMPLATE_IRON,
        base: "minecraft:chainmail_chestplate",
        addition: AdditionTag::Iron,
        result: "minecraft:iron_chestplate",
    },
    UpgradeRule {
        template: TEMPLATE_IRON,
        base: "minecraft:chainmail_helmet",
        addition: AdditionTag::Iron,
        result: "minecraft:iron_helmet",
    },
    UpgradeRule {
        template: TEMPLATE_IRON,
        base: "minecraft:chainmail_leggings",
        addition: AdditionTag::Iron,
        result: "minecraft:iron_leggings",
    },
    UpgradeRule {
        template: TEMPLATE_DIAMOND,
        base: "minecraft:golden_axe",
        addition: AdditionTag::Diamond,
        result: "minecraft:diamond_axe",
    },
    UpgradeRule {
        template: TEMPLATE_DIAMOND,
        base: "minecraft:golden_boots",
        addition: AdditionTag::Diamond,
        result: "minecraft:diamond_boots",
    },
    UpgradeRule {
        template: TEMPLATE_DIAMOND,
        base: "minecraft:golden_chestplate",
        addition: AdditionTag::Diamond,
        result: "minecraft:diamond_chestplate",
    },
    UpgradeRule {
        template: TEMPLATE_DIAMOND,
        base: "minecraft:golden_helmet",
        addition: AdditionTag::Diamond,
        result: "minecraft:diamond_helmet",
    },
    UpgradeRule {
        template: TEMPLATE_DIAMOND,
        base: "minecraft:golden_hoe",
        addition: AdditionTag::Diamond,
        result: "minecraft:diamond_hoe",
    },
    UpgradeRule {
        template: TEMPLATE_DIAMOND,
        base: "minecraft:golden_leggings",
        addition: AdditionTag::Diamond,
        result: "minecraft:diamond_leggings",
    },
    UpgradeRule {
        template: TEMPLATE_DIAMOND,
        base: "minecraft:golden_pickaxe",
        addition: AdditionTag::Diamond,
        result: "minecraft:diamond_pickaxe",
    },
    UpgradeRule {
        template: TEMPLATE_DIAMOND,
        base: "minecraft:golden_shovel",
        addition: AdditionTag::Diamond,
        result: "minecraft:diamond_shovel",
    },
    UpgradeRule {
        template: TEMPLATE_DIAMOND,
        base: "minecraft:golden_sword",
        addition: AdditionTag::Diamond,
        result: "minecraft:diamond_sword",
    },
    UpgradeRule {
        template: TEMPLATE_GOLD,
        base: "minecraft:iron_axe",
        addition: AdditionTag::Gold,
        result: "minecraft:golden_axe",
    },
    UpgradeRule {
        template: TEMPLATE_GOLD,
        base: "minecraft:iron_boots",
        addition: AdditionTag::Gold,
        result: "minecraft:golden_boots",
    },
    UpgradeRule {
        template: TEMPLATE_GOLD,
        base: "minecraft:iron_chestplate",
        addition: AdditionTag::Gold,
        result: "minecraft:golden_chestplate",
    },
    UpgradeRule {
        template: TEMPLATE_GOLD,
        base: "minecraft:iron_helmet",
        addition: AdditionTag::Gold,
        result: "minecraft:golden_helmet",
    },
    UpgradeRule {
        template: TEMPLATE_GOLD,
        base: "minecraft:iron_hoe",
        addition: AdditionTag::Gold,
        result: "minecraft:golden_hoe",
    },
    UpgradeRule {
        template: TEMPLATE_GOLD,
        base: "minecraft:iron_leggings",
        addition: AdditionTag::Gold,
        result: "minecraft:golden_leggings",
    },
    UpgradeRule {
        template: TEMPLATE_GOLD,
        base: "minecraft:iron_pickaxe",
        addition: AdditionTag::Gold,
        result: "minecraft:golden_pickaxe",
    },
    UpgradeRule {
        template: TEMPLATE_GOLD,
        base: "minecraft:iron_shovel",
        addition: AdditionTag::Gold,
        result: "minecraft:golden_shovel",
    },
    UpgradeRule {
        template: TEMPLATE_GOLD,
        base: "minecraft:iron_sword",
        addition: AdditionTag::Gold,
        result: "minecraft:golden_sword",
    },
    UpgradeRule {
        template: TEMPLATE_IRON,
        base: "minecraft:stone_axe",
        addition: AdditionTag::Iron,
        result: "minecraft:iron_axe",
    },
    UpgradeRule {
        template: TEMPLATE_IRON,
        base: "minecraft:stone_hoe",
        addition: AdditionTag::Iron,
        result: "minecraft:iron_hoe",
    },
    UpgradeRule {
        template: TEMPLATE_IRON,
        base: "minecraft:stone_pickaxe",
        addition: AdditionTag::Iron,
        result: "minecraft:iron_pickaxe",
    },
    UpgradeRule {
        template: TEMPLATE_IRON,
        base: "minecraft:stone_shovel",
        addition: AdditionTag::Iron,
        result: "minecraft:iron_shovel",
    },
    UpgradeRule {
        template: TEMPLATE_IRON,
        base: "minecraft:stone_sword",
        addition: AdditionTag::Iron,
        result: "minecraft:iron_sword",
    },
];

/// The rule for one `(template, base)` pair.
#[must_use]
pub fn rule_for(template: &str, base: &str) -> Option<&'static UpgradeRule> {
    UPGRADE_RULES
        .iter()
        .find(|r| r.template == template && r.base == base)
}

/// The unique rule producing `result`, if `result` is one of the 27 upgrades.
#[must_use]
pub fn rule_by_result(result: &str) -> Option<&'static UpgradeRule> {
    UPGRADE_RULES.iter().find(|r| r.result == result)
}

/// A prepared sized-upgrade offer recorded for one player until their inventory changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub result_id: String,
    pub tag: AdditionTag,
    pub template_id: &'static str,
    pub base_id: &'static str,
    pub result_count: u32,
    pub template_count: u32,
    pub base_count: u32,
}

/// What an inventory change means for a recorded offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfferDecision {
    /// The upgraded result arrived in the inventory: consume the extra additions.
    Charge,
    /// A station input came back (the table was closed or cleared): forget the offer.
    Clear,
    /// An unrelated change (e.g. the trailing detection of the input placement): keep.
    Keep,
}

/// The total count of `item` in `(item id, count)` rows.
#[must_use]
pub fn item_total(rows: &[(&str, u32)], item: &str) -> u32 {
    rows.iter()
        .filter(|(id, _)| *id == item)
        .map(|(_, count)| *count)
        .sum()
}

/// Decide what an offer means given the player's current `(item id, count)` inventory.
#[must_use]
pub fn offer_decision(offer: &Offer, inventory: &[(&str, u32)]) -> OfferDecision {
    if item_total(inventory, &offer.result_id) > offer.result_count {
        OfferDecision::Charge
    } else if item_total(inventory, offer.template_id) > offer.template_count
        || item_total(inventory, offer.base_id) > offer.base_count
    {
        OfferDecision::Clear
    } else {
        OfferDecision::Keep
    }
}

/// The result id when the smithing inputs satisfy one carried upgrade recipe.
///
/// `tag_contains` answers whether an item id belongs to a convention tag in the
/// loaded world; `addition_count` is the number of additions in the smithing slot.
#[must_use]
pub fn upgrade_result(
    template: &str,
    base: &str,
    addition: &str,
    addition_count: u32,
    tag_contains: impl Fn(AdditionTag, &str) -> bool,
) -> Option<&'static str> {
    let rule = rule_for(template, base)?;
    if addition_count == UPGRADE_COUNT && tag_contains(rule.addition, addition) {
        Some(rule.result)
    } else {
        None
    }
}

/// Plan removing `needed` matching additions from `(slot, item id, count)` rows.
///
/// Returns `None` when the available stock is short, so a smithing result is never
/// offered unless the whole four-piece cost can be paid. Slots are visited in order;
/// a slot is cleared (`None`) when fully consumed, otherwise reduced to its remainder.
#[must_use]
pub fn plan_extra_consumption(
    slots: &[(u32, &str, u32)],
    tag: AdditionTag,
    needed: u32,
    in_tag: impl Fn(AdditionTag, &str) -> bool,
) -> Option<Vec<(u32, Option<u32>)>> {
    let mut left = needed;
    let mut plan = Vec::new();
    for &(slot, item, count) in slots {
        if left == 0 {
            break;
        }
        if !in_tag(tag, item) || count == 0 {
            continue;
        }
        let taken = count.min(left);
        left -= taken;
        let remain = count - taken;
        plan.push((slot, (remain > 0).then_some(remain)));
    }
    (left == 0).then_some(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn always(_: AdditionTag, _: &str) -> bool {
        true
    }

    #[test]
    fn upgrade_rules_match_the_jar_inventory() {
        assert_eq!(UPGRADE_RULES.len(), 27);
        assert_eq!(upgrade_bases().len(), 27);
        assert_eq!(UPGRADE_TEMPLATES.len(), 3);
        assert_eq!(UPGRADE_ADDITION_ITEMS.len(), 3);
        for (template, expected) in [
            (TEMPLATE_IRON, 9),
            (TEMPLATE_GOLD, 9),
            (TEMPLATE_DIAMOND, 9),
        ] {
            let count = UPGRADE_RULES
                .iter()
                .filter(|r| r.template == template)
                .count();
            assert_eq!(count, expected, "template {template}");
        }
        for (template, base, result) in [
            (
                TEMPLATE_IRON,
                "minecraft:chainmail_boots",
                "minecraft:iron_boots",
            ),
            (
                TEMPLATE_DIAMOND,
                "minecraft:golden_pickaxe",
                "minecraft:diamond_pickaxe",
            ),
            (
                TEMPLATE_GOLD,
                "minecraft:iron_sword",
                "minecraft:golden_sword",
            ),
            (
                TEMPLATE_IRON,
                "minecraft:stone_shovel",
                "minecraft:iron_shovel",
            ),
        ] {
            let addition = match template {
                TEMPLATE_IRON => "minecraft:iron_ingot",
                TEMPLATE_GOLD => "minecraft:gold_ingot",
                _ => "minecraft:diamond",
            };
            assert_eq!(
                upgrade_result(template, base, addition, 4, always),
                Some(result)
            );
        }
        assert_eq!(
            upgrade_result(
                TEMPLATE_IRON,
                "minecraft:stone_pickaxe",
                "minecraft:iron_ingot",
                3,
                always,
            ),
            None,
        );
    }

    #[test]
    fn extra_consumption_draws_three_from_available_slots() {
        let slots = [
            (0, "minecraft:iron_ingot", 1),
            (5, "minecraft:iron_ingot", 2),
            (9, "minecraft:gold_ingot", 4),
        ];
        let in_tag = |tag: AdditionTag, item: &str| {
            (tag == AdditionTag::Iron && item == "minecraft:iron_ingot")
                || (tag == AdditionTag::Gold && item == "minecraft:gold_ingot")
        };
        assert_eq!(
            plan_extra_consumption(&slots, AdditionTag::Iron, 3, in_tag),
            Some(vec![(0, None), (5, None)]),
        );
        let short = [(0, "minecraft:iron_ingot", 2)];
        assert_eq!(
            plan_extra_consumption(&short, AdditionTag::Iron, 3, always),
            None
        );
    }

    #[test]
    fn offer_decision_charges_on_result_and_clears_on_cancel() {
        let offer = Offer {
            result_id: "minecraft:iron_boots".to_owned(),
            tag: AdditionTag::Iron,
            template_id: TEMPLATE_IRON,
            base_id: "minecraft:chainmail_boots",
            result_count: 0,
            template_count: 0,
            base_count: 0,
        };
        // The result reached the inventory: charge the three extra additions.
        assert_eq!(
            offer_decision(
                &offer,
                &[("minecraft:iron_boots", 1), ("minecraft:iron_ingot", 3),],
            ),
            OfferDecision::Charge,
        );
        // The trailing inventory change from placing the station inputs: keep waiting.
        assert_eq!(
            offer_decision(&offer, &[("minecraft:iron_ingot", 3)]),
            OfferDecision::Keep,
        );
        // A cancelled table returns its template or base: forget the offer.
        assert_eq!(
            offer_decision(&offer, &[(TEMPLATE_IRON, 1), ("minecraft:iron_ingot", 3)],),
            OfferDecision::Clear,
        );
        assert_eq!(
            offer_decision(
                &offer,
                &[
                    ("minecraft:chainmail_boots", 1),
                    ("minecraft:iron_ingot", 3)
                ],
            ),
            OfferDecision::Clear,
        );
    }
}
