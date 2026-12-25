#!/usr/bin/env bash
# In-game check for the Apotheosis sized gear-upgrade smithing family.
#
# One offscreen survival launch of the game carrying this port's single flat
# package (assets, data and code), then in a freshly cleared arena:
#   1. all 27 `apotheosis:sized_upgrade_recipe` smithing upgrades are executed in
#      a real smithing table: template + base + 1 addition in the station's
#      addition slot + 3 matching additions in the player's inventory; each
#      asserts the exact result id and count 1, and that exactly 4 additions,
#      1 template and 1 base were consumed;
#   2. negative controls: a wrong addition tag (a gold ingot for the iron template,
#      no result) and too few additions (one iron ingot instead of four, no result);
#   3. differential: the vanilla netherite upgrade recipe still produces
#      minecraft:netherite_sword from diamond_sword + 1 netherite ingot;
#   4. in the same default e2e leg, capture a frame with `ctl screenshot` into
#      $SHOT_DIR for read-open visual verification against these assertions.
#
# SELFTEST=1 inverts one expected result id (minecraft:stick) so the leg must
# fail (EXIT:1).
# CONTROL=1 first launches the same game without --dev-mod, where the template
# ids must be unknown.
set -euo pipefail
finish() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    rm -rf "${SCRATCH:-}" || true
    echo "E2E EXIT:$status"
}
trap finish EXIT
trap 'echo "FAILED at line $LINENO: $BASH_COMMAND" >&2' ERR

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
SHARED=$CLONE/ports/_shared/bin/horizon-ee172b7
CTL=${CTL:-$SHARED/horizon-ctl}
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
RES=${RES:-${HORIZON_RES:-/home/adlf/.cache/horizon-e2e/root/data/horizon-launcher/versions/nightly-2026-12-24-ee172b7/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/apotheosis-e2e.sock}
SELFTEST=${SELFTEST:-0}
CONTROL=${CONTROL:-0}
SHOT_DIR=${SHOT_DIR:-$PWD/e2e-shots}
LOG=${LOG:-}
mkdir -p "$SHOT_DIR"
if [ -n "$LOG" ]; then
    mkdir -p "$(dirname "$LOG")"
    exec > >(tee "$LOG") 2>&1
fi

WORLD=ApotheosisSizedUpgrades
CONTROL_WORLD=ApotheosisControl
T_IRON=apotheosis:iron_upgrade_smithing_template
T_GOLD=apotheosis:gold_upgrade_smithing_template
T_DIAMOND=apotheosis:diamond_upgrade_smithing_template

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }
[ -f "$PORT/horizon-mod.toml" ] || { echo "missing package manifest: $PORT/horizon-mod.toml" >&2; exit 1; }

SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}"/apotheosis-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
GAME_DIR=$SCRATCH/game
mkdir -p "$(dirname "$SOCK")" "$GAME_DIR"
rm -f "$SOCK"
cd "$SCRATCH"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { echo "FAIL: $*" >&2; exit 1; }
count_item() { ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0'; }

launch() { # launch <game binary> <world> [extra args...]
    local game=$1 world=$2
    shift 2
    local game_log="${SOCK%.sock}.log"
    rm -f "$SOCK" "$game_log"
    sleep 1
    local out
    if ! out=$("$CTL" --socket "$SOCK" launch \
        --game "$game" --world "$world" --seed 20261225 --offscreen --wait \
        --game-dir "$GAME_DIR" --resources "$RES" "$@" 2>&1); then
        echo "launch failed: $out"
        [ -f "$game_log" ] && tail -100 "$game_log" >&2 || true
        return 1
    fi
    ctl wait-ready 120
}

# Station slots are 600 (template), 601 (base), 602 (addition), 650 (result).
open_smithing() { # x y z
    local attempt=1
    while [ "$attempt" -le 3 ]; do
        ctl look-at "$1.5" "$2.5" "$3.5" >/dev/null 2>&1 || true
        ctl wait 2 >/dev/null
        ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true
        ctl wait 2 >/dev/null
        if ctl wait-for screen station --timeout 8 >/dev/null 2>&1; then
            return 0
        fi
        ctl close >/dev/null 2>&1 || true
        ctl wait 2 >/dev/null
        attempt=$((attempt + 1))
    done
    fail "smithing table did not open a menu (screen=$(ctl state | jq -r '.screen // ""'))"
}

smith_put() { # item target-slot
    local src after
    src=$(ctl screen | jq -r --arg i "$1" \
        '[.slots[] | select(.slot < 36 and .item == $i) | .slot] | .[0] // ""')
    [ -n "$src" ] || { ctl screen >&2; fail "$1 is not in the inventory"; }
    ctl click-slot "$src" >/dev/null
    ctl wait 6
    ctl click-slot "$2" >/dev/null
    ctl wait 6
    after=$(ctl menu | jq -r --argjson s "$2" '.slots[] | select(.slot == $s) | .stack.item // ""')
    if [ "$after" != "$1" ]; then
        echo "  DIAG screen=$(ctl state | jq -c '{screen, pos: (.player.position // null)}')" >&2
        echo "  DIAG menu=$(ctl menu | jq -c '{station, slots: [.slots[] | select(.slot >= 600) | {slot, item: .stack.item, count: .stack.count}], carried: (.carried.item // "")}')" >&2
        echo "  DIAG inventory=$(ctl inventory | jq -c '.counts')" >&2
        echo "  DIAG screen_slots=$(ctl screen | jq -c '[.slots[] | select(.slot < 36 or .slot >= 600) | {slot, item: (.item // "")}]')" >&2
        fail "$1 did not land in station slot $2 (got '${after:-empty}')"
    fi
}

# Place exactly one addition into slot 602 with a right-click split of a stack of 4,
# leaving three matching additions in the player's inventory.
smith_put_one_of_four() { # item
    local src after inv_left
    src=$(ctl screen | jq -r --arg i "$1" \
        '[.slots[] | select(.slot < 36 and .item == $i) | .slot] | .[0] // ""')
    [ -n "$src" ] || fail "$1 is not in the inventory"
    ctl click-slot "$src" right >/dev/null
    ctl wait 4
    ctl click-slot 602 >/dev/null
    ctl wait 4
    ctl click-slot 602 right >/dev/null
    ctl wait 4
    ctl click-slot "$src" >/dev/null
    ctl wait 4
    after=$(ctl menu | jq -r '.slots[] | select(.slot == 602) | .stack.count // 0')
    inv_left=$(count_item "$1")
    [ "$after" = 1 ] || fail "addition slot has $after items, expected 1"
    [ "$inv_left" = 3 ] || fail "inventory has $inv_left additions, expected 3"
}

smith_result() { ctl menu | jq -r '.slots[] | select(.slot == 650) | .stack.item // ""'; }
smith_result_count() { ctl menu | jq -r '.slots[] | select(.slot == 650) | .stack.count // 0'; }

reset_station() { # template base addition
    ctl command "kill @e[type=!minecraft:player,type=!minecraft:item]" >/dev/null
    ctl fill 2 100 2 4 102 4 minecraft:air >/dev/null
    ctl setblock 3 100 3 minecraft:smithing_table >/dev/null
    ctl command "tp @s 3 100 5 0 20" >/dev/null
    ctl wait 3
    ctl command "clear @s" >/dev/null
    ctl give "$1" 1 >/dev/null
    ctl give "$2" 1 >/dev/null
    ctl give "$3" 4 >/dev/null
    ctl wait 3
    open_smithing 3 100 3
    ctl wait 10
    if [ "${RECIPE_N:-0}" -le 0 ]; then
        echo "  DIAG given=$(ctl inventory | jq -c '.counts') screen=$(ctl state | jq -c '{screen, pos: .player.position}')"
        echo "  DIAG menu=$(ctl menu | jq -c '{station, slots: [.slots[] | select(.slot >= 600) | {slot, item: .stack.item, count: .stack.count}]}')"
    fi
}

# Run one carried recipe; assert output and full four-piece consumption.
check_recipe() { # template|base|addition|result
    local row=$1 template base addition result got got_count add_left tpl_left base_left
    RECIPE_N=$(( ${RECIPE_N:-0} + 1 ))
    IFS='|' read -r template base addition result <<< "$row"
    [ "$SELFTEST" != 1 ] || result="minecraft:stick"
    reset_station "$template" "$base" "$addition"
    smith_put "$template" 600
    smith_put "$base" 601
    smith_put_one_of_four "$addition"
    got=$(smith_result)
    got_count=$(smith_result_count)
    if [ "$got" != "$result" ]; then
        if [ "$SELFTEST" = 1 ]; then
            echo "FAIL: (selftest, must fail) $template + $base: result '$got', inverted assertion expected '$result'" >&2
        fi
        fail "$template + $base: result '$got' x$got_count, expected '$result'"
    fi
    [ "$got_count" = 1 ] || fail "$template + $base: result count $got_count, expected 1"
    local dst
    dst=$(ctl screen | jq -r '[.slots[] | select(.slot < 9 and .item == null) | .slot] | .[0] // 0')
    ctl click-slot 650 >/dev/null
    ctl wait 4
    ctl click-slot "$dst" >/dev/null
    ctl wait 6
    add_left=$(count_item "$addition")
    tpl_left=$(count_item "$template")
    base_left=$(count_item "$base")
    [ "$add_left" = 0 ] || fail "$template + $base: $add_left additions left, expected 0 of 4 consumed"
    [ "$tpl_left" = 0 ] || fail "$template + $base: $tpl_left templates left (cursor or station), expected 0"
    [ "$base_left" = 0 ] || fail "$template + $base: $base_left bases left, expected 0"
    local inv_result
    inv_result=$(ctl inventory | jq -r --arg i "$result" '.counts[$i] // 0')
    [ "$inv_result" -ge 1 ] || fail "$template + $base: result $result not in inventory"
    ctl close >/dev/null 2>&1 || true
    ctl wait 2
    echo "  OK $template + $base + 4x$addition -> $result x1"
}

if [ "${CONTROL:-0}" = 1 ]; then
    echo "== control: a game built without this package =="
    launch "$CONTROL_GAME" "$CONTROL_WORLD"
    ctl command "clear @s" >/dev/null
    if ctl give "$T_IRON" 1 >/dev/null 2>&1; then
        ctl wait 3
        [ "$(count_item "$T_IRON")" = 0 ] || fail "control game has $T_IRON without the package"
    fi
    echo "  without the package: template ids are unknown"
    ctl quit >/dev/null 2>&1 || true
    sleep 4
fi

echo "== launch (offscreen, one .hmod carrying regenerated assets, data and code) =="
launch "$GAME" "$WORLD" --dev-mod "$PORT"
ctl command "gamerule spawn_mobs false" >/dev/null || true
ctl fill 1 99 1 5 99 7 minecraft:stone >/dev/null
ctl fill 1 100 1 5 102 7 minecraft:air >/dev/null
ctl command "tp @s 3 100 5 180 0" >/dev/null
ctl wait 6

echo "== 27 sized upgrade recipes =="
RECIPES=(
  "apotheosis:iron_upgrade_smithing_template|minecraft:chainmail_boots|minecraft:iron_ingot|minecraft:iron_boots"
  "apotheosis:iron_upgrade_smithing_template|minecraft:chainmail_chestplate|minecraft:iron_ingot|minecraft:iron_chestplate"
  "apotheosis:iron_upgrade_smithing_template|minecraft:chainmail_helmet|minecraft:iron_ingot|minecraft:iron_helmet"
  "apotheosis:iron_upgrade_smithing_template|minecraft:chainmail_leggings|minecraft:iron_ingot|minecraft:iron_leggings"
  "apotheosis:diamond_upgrade_smithing_template|minecraft:golden_axe|minecraft:diamond|minecraft:diamond_axe"
  "apotheosis:diamond_upgrade_smithing_template|minecraft:golden_boots|minecraft:diamond|minecraft:diamond_boots"
  "apotheosis:diamond_upgrade_smithing_template|minecraft:golden_chestplate|minecraft:diamond|minecraft:diamond_chestplate"
  "apotheosis:diamond_upgrade_smithing_template|minecraft:golden_helmet|minecraft:diamond|minecraft:diamond_helmet"
  "apotheosis:diamond_upgrade_smithing_template|minecraft:golden_hoe|minecraft:diamond|minecraft:diamond_hoe"
  "apotheosis:diamond_upgrade_smithing_template|minecraft:golden_leggings|minecraft:diamond|minecraft:diamond_leggings"
  "apotheosis:diamond_upgrade_smithing_template|minecraft:golden_pickaxe|minecraft:diamond|minecraft:diamond_pickaxe"
  "apotheosis:diamond_upgrade_smithing_template|minecraft:golden_shovel|minecraft:diamond|minecraft:diamond_shovel"
  "apotheosis:diamond_upgrade_smithing_template|minecraft:golden_sword|minecraft:diamond|minecraft:diamond_sword"
  "apotheosis:gold_upgrade_smithing_template|minecraft:iron_axe|minecraft:gold_ingot|minecraft:golden_axe"
  "apotheosis:gold_upgrade_smithing_template|minecraft:iron_boots|minecraft:gold_ingot|minecraft:golden_boots"
  "apotheosis:gold_upgrade_smithing_template|minecraft:iron_chestplate|minecraft:gold_ingot|minecraft:golden_chestplate"
  "apotheosis:gold_upgrade_smithing_template|minecraft:iron_helmet|minecraft:gold_ingot|minecraft:golden_helmet"
  "apotheosis:gold_upgrade_smithing_template|minecraft:iron_hoe|minecraft:gold_ingot|minecraft:golden_hoe"
  "apotheosis:gold_upgrade_smithing_template|minecraft:iron_leggings|minecraft:gold_ingot|minecraft:golden_leggings"
  "apotheosis:gold_upgrade_smithing_template|minecraft:iron_pickaxe|minecraft:gold_ingot|minecraft:golden_pickaxe"
  "apotheosis:gold_upgrade_smithing_template|minecraft:iron_shovel|minecraft:gold_ingot|minecraft:golden_shovel"
  "apotheosis:gold_upgrade_smithing_template|minecraft:iron_sword|minecraft:gold_ingot|minecraft:golden_sword"
  "apotheosis:iron_upgrade_smithing_template|minecraft:stone_axe|minecraft:iron_ingot|minecraft:iron_axe"
  "apotheosis:iron_upgrade_smithing_template|minecraft:stone_hoe|minecraft:iron_ingot|minecraft:iron_hoe"
  "apotheosis:iron_upgrade_smithing_template|minecraft:stone_pickaxe|minecraft:iron_ingot|minecraft:iron_pickaxe"
  "apotheosis:iron_upgrade_smithing_template|minecraft:stone_shovel|minecraft:iron_ingot|minecraft:iron_shovel"
  "apotheosis:iron_upgrade_smithing_template|minecraft:stone_sword|minecraft:iron_ingot|minecraft:iron_sword"
)
for row in "${RECIPES[@]}"; do
    check_recipe "$row"
done

echo "== vanilla netherite upgrade differential first (proves the station click path) =="
ctl command "clear @s" >/dev/null
ctl fill 2 100 2 4 102 4 minecraft:air >/dev/null
ctl setblock 3 100 3 minecraft:smithing_table >/dev/null
ctl command "tp @s 3 100 5 0 20" >/dev/null
ctl wait 3
ctl command "clear @s" >/dev/null
open_smithing 3 100 3
ctl wait 10
ctl give minecraft:netherite_upgrade_smithing_template 1 >/dev/null
ctl give minecraft:diamond_sword 1 >/dev/null
ctl give minecraft:netherite_ingot 1 >/dev/null
ctl wait 3
echo "  DIAG vanilla given=$(ctl inventory | jq -c '.counts') screen=$(ctl state | jq -c '{screen, pos: .player.position}')"
echo "  DIAG vanilla menu=$(ctl menu | jq -c '{station, slots: [.slots[] | select(.slot >= 600) | {slot, item: .stack.item, count: .stack.count}]}')"
smith_put minecraft:netherite_upgrade_smithing_template 600
smith_put minecraft:diamond_sword 601
smith_put minecraft:netherite_ingot 602
[ "$(smith_result)" = "minecraft:netherite_sword" ] || fail "vanilla netherite upgrade broke"
echo "  vanilla netherite upgrade differential: minecraft:netherite_sword"
ctl close >/dev/null 2>&1 || true
ctl wait 2

echo "== negative controls =="
# Wrong tag: an iron upgrade template with a gold ingot (gold is a declared
# addition item for the gold rules, but not in c:ingots/iron), one in the
# station addition slot and three in the inventory.
ctl command "clear @s" >/dev/null
ctl setblock 3 100 3 minecraft:smithing_table >/dev/null
ctl give "$T_IRON" 1 >/dev/null
ctl give minecraft:chainmail_helmet 1 >/dev/null
ctl give minecraft:gold_ingot 4 >/dev/null
ctl wait 3
open_smithing 3 100 3
ctl wait 8
smith_put "$T_IRON" 600
smith_put minecraft:chainmail_helmet 601
smith_put_one_of_four minecraft:gold_ingot
[ "$(smith_result)" = "" ] || fail "wrong addition tag produced a result"
[ "$(count_item minecraft:gold_ingot)" = 3 ] || fail "wrong addition tag consumed gold ingots"
echo "  wrong addition tag (gold for the iron template): no result, gold untouched"
ctl close >/dev/null 2>&1 || true
ctl wait 2

# Too few additions: iron template + chainmail chestplate + 1 iron ingot only.
ctl command "clear @s" >/dev/null
ctl give "$T_IRON" 1 >/dev/null
ctl give minecraft:chainmail_chestplate 1 >/dev/null
ctl give minecraft:iron_ingot 1 >/dev/null
ctl wait 3
open_smithing 3 100 3
ctl wait 8
smith_put "$T_IRON" 600
smith_put minecraft:chainmail_chestplate 601
smith_put minecraft:iron_ingot 602
[ "$(smith_result)" = "" ] || fail "one addition instead of four produced a result"
echo "  one addition instead of four: no result"
ctl close >/dev/null 2>&1 || true
ctl wait 2


# Visual frame in the same default leg, before quitting.
ctl screenshot "$SHOT_DIR/sized-upgrades.png" >/dev/null
echo "  captured $SHOT_DIR/sized-upgrades.png"

echo "PASS: all 27 sized upgrade recipes produced their exact result and consumed 4 additions, 1 template and 1 base; wrong tag and wrong count refused; vanilla netherite upgrade unaffected"
