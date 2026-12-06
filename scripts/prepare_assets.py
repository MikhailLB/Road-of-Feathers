#!/usr/bin/env python3
import json
import os
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SRC_GAMEPLAY = ROOT / "Road_of_Feathers_assets" / "Road_of_Feathers_gameplay_assets"
SRC_EXTRA = ROOT / "Road_of_Feathers_assets" / "Road_of_Feathers_additional_assets"
XCASSETS = ROOT / "RoadOfFeathers" / "Resources" / "Assets.xcassets"


def write_json(path: Path, data: dict):
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(data, f, indent=2)
        f.write("\n")


def save_imageset(name: str, image: Image.Image, preserve_vector: bool = False):
    folder = XCASSETS / f"{name}.imageset"
    folder.mkdir(parents=True, exist_ok=True)
    filename = f"{name}.png"
    image.save(folder / filename, format="PNG", optimize=True)
    write_json(
        folder / "Contents.json",
        {
            "images": [
                {
                    "filename": filename,
                    "idiom": "universal",
                }
            ],
            "info": {"author": "xcode", "version": 1},
        },
    )


def build_app_icon():
    icon_src = Image.open(SRC_EXTRA / "Icon.webp").convert("RGB")
    icon_1024 = icon_src.resize((1024, 1024), Image.Resampling.LANCZOS)
    folder = XCASSETS / "AppIcon.appiconset"
    folder.mkdir(parents=True, exist_ok=True)
    icon_1024.save(folder / "AppIcon-1024.png", format="PNG", optimize=True)
    write_json(
        folder / "Contents.json",
        {
            "images": [
                {
                    "filename": "AppIcon-1024.png",
                    "idiom": "universal",
                    "platform": "ios",
                    "size": "1024x1024",
                }
            ],
            "info": {"author": "xcode", "version": 1},
        },
    )


def extract_sound_buttons():
    # From game_buttons_2.webp:
    # segments along X: (49,337)=BACK, (377,666)=PAUSE, (732,998)=SOUND_OFF, (1009,1273)=SOUND_ON
    im = Image.open(SRC_GAMEPLAY / "game_buttons_2.webp").convert("RGBA")
    sound_off = im.crop((726, 68, 1004, 333))
    sound_on = im.crop((1003, 68, 1279, 333))
    save_imageset("btn_sound_off", sound_off)
    save_imageset("btn_sound_on", sound_on)


def main():
    XCASSETS.mkdir(parents=True, exist_ok=True)
    write_json(
        XCASSETS / "Contents.json",
        {"info": {"author": "xcode", "version": 1}},
    )

    # Color Accent
    accent_dir = XCASSETS / "AccentColor.colorset"
    accent_dir.mkdir(parents=True, exist_ok=True)
    write_json(
        accent_dir / "Contents.json",
        {
            "colors": [
                {
                    "color": {
                        "color-space": "srgb",
                        "components": {
                            "alpha": "1.000",
                            "blue": "0.145",
                            "green": "0.620",
                            "red": "0.945",
                        },
                    },
                    "idiom": "universal",
                }
            ],
            "info": {"author": "xcode", "version": 1},
        },
    )

    build_app_icon()

    direct_gameplay = {
        "chicken_asset": "chicken_asset.webp",
        "feather_asset": "feather_asset.webp",
        "finish_house_asset": "finish_house_asset.webp",
        "barrier_asset": "barrier_asset.webp",
        "flower_asset": "flower_asset.webp",
        "stone_asset": "stone_asset.webp",
        "tree_asset": "tree_asset.webp",
        "game_frame": "game_frame.webp",
        "game_background": "game_background.webp",
        "levels_background": "levels_background.webp",
        "feather_counter_button": "feather_counter_button.webp",
        "level_button": "level_button.webp",
        "level_frame_button": "level_frame_button.webp",
    }

    # Plank sprites are stretched under text, so their transparent margins must go.
    trimmed = {"level_frame_button", "feather_counter_button", "level_button"}

    for asset_name, filename in direct_gameplay.items():
        im = Image.open(SRC_GAMEPLAY / filename)
        if im.mode not in ("RGB", "RGBA"):
            im = im.convert("RGBA")
        if asset_name in trimmed:
            im = im.crop(im.split()[-1].getbbox())
        save_imageset(asset_name, im)

    direct_extra = {
        "game_logo": "Game_Name.webp",
        "loading_vertical": "Vertical_Loading_Screen.webp",
        "loading_horizontal": "Horizontal_Loading_Screen.webp",
    }

    for asset_name, filename in direct_extra.items():
        im = Image.open(SRC_EXTRA / filename)
        if im.mode not in ("RGB", "RGBA"):
            im = im.convert("RGBA")
        save_imageset(asset_name, im)

    extract_sound_buttons()
    print(f"Assets generated successfully at {XCASSETS}")


if __name__ == "__main__":
    main()
