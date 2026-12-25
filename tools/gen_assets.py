#!/usr/bin/env python3
"""Regenerate every Apotheosis template item asset and content declaration.

All art is drawn from code (Pillow) — zero bytes come from the ATM10 jar whose
assets are All Rights Reserved (the mod's code is MIT). `--check` verifies that
the tree matches the generator byte for byte.
"""

from __future__ import annotations

import argparse
import io
import json
from pathlib import Path

from PIL import Image, ImageDraw

PORT = Path(__file__).resolve().parent.parent
ID = "apotheosis"
TEMPLATES = {
    "iron_upgrade_smithing_template": ("Iron Upgrade Smithing Template", (214, 214, 214)),
    "gold_upgrade_smithing_template": ("Gold Upgrade Smithing Template", (250, 208, 86)),
    "diamond_upgrade_smithing_template": ("Diamond Upgrade Smithing Template", (92, 224, 220)),
}


def template_png(accent: tuple[int, int, int]) -> bytes:
    """Draw a 16x16 smithing-template icon: parchment, rim and metal inlay."""
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rectangle((2, 1, 13, 14), fill=(232, 222, 196, 255), outline=(96, 78, 54, 255))
    d.rectangle((3, 2, 12, 13), outline=accent + (255,))
    d.rectangle((5, 4, 10, 11), fill=(74, 62, 48, 255), outline=accent + (255,))
    d.line((8, 5, 8, 10), fill=accent + (255,), width=2)
    d.line((6, 7, 10, 7), fill=accent + (255,), width=2)
    d.point((4, 3), fill=(255, 255, 255, 255))
    d.point((11, 12), fill=(255, 255, 255, 255))
    buf = io.BytesIO()
    img.save(buf, format="PNG", optimize=True)
    return buf.getvalue()


def json_bytes(value: object) -> bytes:
    return (json.dumps(value, indent=2, ensure_ascii=False) + "\n").encode()


def build() -> dict[Path, bytes]:
    files: dict[Path, bytes] = {}
    for name, (title, accent) in TEMPLATES.items():
        files[PORT / f"assets/{ID}/items/{name}.json"] = json_bytes(
            {"model": {"type": "minecraft:model", "model": f"{ID}:item/{name}"}}
        )
        files[PORT / f"assets/{ID}/models/item/{name}.json"] = json_bytes(
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{ID}:item/{name}"},
            }
        )
        files[PORT / f"assets/{ID}/textures/item/{name}.png"] = template_png(accent)
        files[PORT / f"data/{ID}/horizon/item/{name}.json"] = json_bytes(
            {"template": "minecraft:paper"}
        )
    files[PORT / f"assets/{ID}/lang/en_us.json"] = json_bytes(
        {f"item.{ID}.{name}": title for name, (title, _) in TEMPLATES.items()}
    )
    files[PORT / f"data/{ID}/horizon/creative_tab/{ID}.json"] = json_bytes(
        {
            "title": "itemGroup.apotheosis",
            "icon": f"{ID}:iron_upgrade_smithing_template",
            "items": [f"{ID}:{name}" for name in TEMPLATES],
        }
    )
    return files


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    expected = build()
    bad = [p for p, data in expected.items() if not p.is_file() or p.read_bytes() != data]
    extra = [
        p
        for base in (PORT / f"assets/{ID}", PORT / f"data/{ID}")
        for p in base.rglob("*")
        if p.is_file() and p not in expected
    ]
    if args.check:
        if bad or extra:
            for p in bad:
                print(f"MISMATCH: {p.relative_to(PORT)}")
            for p in extra:
                print(f"EXTRA: {p.relative_to(PORT)}")
            return 1
        print(f"gen_assets --check: {len(expected)} files byte-identical")
        return 0
    for p, data in expected.items():
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(data)
    print(f"gen_assets: wrote {len(expected)} regenerated files")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
