#!/usr/bin/env python3
"""Precompute Skin Deep's base 64x64 skin into a compact voxel-face table.

Usage: python3 tools/skin_to_voxels.py assets/skindeep/skin554.png assets/skindeep/skin_voxels.bin
Requires Pillow. It handles the standard wide-arm 64x64 skin layout; this is a
build-time tool only, not a runtime dependency of the native mod.
"""
from __future__ import annotations

import argparse
import struct
from pathlib import Path

from PIL import Image

# Face order must match src/lib.rs.
NEG_X, POS_X, TOP, BOTTOM, BACK, FRONT = range(6)
RECORD = struct.Struct("<bbbB18B")  # x,y,z,mask, RGB for six faces


def part(name: str, xyz: tuple[int, int, int], size: tuple[int, int, int], uv: dict[int, tuple[int, int]]) -> tuple[str, tuple[int, int, int], tuple[int, int, int], dict[int, tuple[int, int]]]:
    return (name, xyz, size, uv)


# Pixel-space pose matches the vanilla wide-arm player model about its body
# pivot: head [-4,-8,-4], body [-4,0,-2], arms at +/-4, legs below y=12.
PARTS = [
    part("head", (-4, -8, -4), (8, 8, 8), {
        TOP: (8, 0), BOTTOM: (16, 0), NEG_X: (0, 8), FRONT: (8, 8),
        POS_X: (16, 8), BACK: (24, 8),
    }),
    part("torso", (-4, 0, -2), (8, 12, 4), {
        TOP: (20, 16), BOTTOM: (28, 16), NEG_X: (16, 20), FRONT: (20, 20),
        POS_X: (28, 20), BACK: (32, 20),
    }),
    part("right_arm", (-8, -2, -2), (4, 12, 4), {
        TOP: (44, 16), BOTTOM: (48, 16), NEG_X: (40, 20), FRONT: (44, 20),
        POS_X: (48, 20), BACK: (52, 20),
    }),
    part("left_arm", (4, -2, -2), (4, 12, 4), {
        TOP: (36, 48), BOTTOM: (40, 48), NEG_X: (32, 52), FRONT: (36, 52),
        POS_X: (40, 52), BACK: (44, 52),
    }),
    part("right_leg", (-4, 12, -2), (4, 12, 4), {
        TOP: (4, 16), BOTTOM: (8, 16), NEG_X: (0, 20), FRONT: (4, 20),
        POS_X: (8, 20), BACK: (12, 20),
    }),
    part("left_leg", (0, 12, -2), (4, 12, 4), {
        TOP: (20, 48), BOTTOM: (24, 48), NEG_X: (16, 52), FRONT: (20, 52),
        POS_X: (24, 52), BACK: (28, 52),
    }),
]


def morton(x: int, y: int, z: int) -> int:
    """Interleave non-negative coordinate bits for even cap sampling."""
    out = 0
    for bit in range(6):
        out |= ((x >> bit) & 1) << (3 * bit)
        out |= ((y >> bit) & 1) << (3 * bit + 1)
        out |= ((z >> bit) & 1) << (3 * bit + 2)
    return out


def add_face(voxels: dict[tuple[int, int, int], list[int]], image: Image.Image,
             xyz: tuple[int, int, int], face: int, uv: tuple[int, int]) -> None:
    px, py = uv
    rgba = image.getpixel((px, py))
    if rgba[3] < 128:
        return
    voxel = voxels.setdefault(xyz, [0, 0, 0, 0, 0, 0, 0])
    voxel[0] |= 1 << face
    voxel[1 + face] = (rgba[0] << 16) | (rgba[1] << 8) | rgba[2]


def build(image_path: Path, output_path: Path) -> int:
    image = Image.open(image_path).convert("RGBA")
    if image.size != (64, 64):
        raise SystemExit(f"Expected a 64x64 Minecraft skin, got {image.size}")

    voxels: dict[tuple[int, int, int], list[int]] = {}
    for _name, (x0, y0, z0), (width, height, depth), faces in PARTS:
        # Each face visits its own skin UV rectangle and associates one texel
        # with the voxel on that face. Transparent texels produce no face.
        for face, (u0, v0) in faces.items():
            if face in (FRONT, BACK):
                for j in range(height):
                    for i in range(width):
                        x = x0 + (i if face == FRONT else width - 1 - i)
                        z = z0 + (depth - 1 if face == FRONT else 0)
                        add_face(voxels, image, (x, y0 + j, z), face, (u0 + i, v0 + j))
            elif face in (NEG_X, POS_X):
                for j in range(height):
                    for k in range(depth):
                        x = x0 if face == NEG_X else x0 + width - 1
                        z = z0 + (depth - 1 - k if face == NEG_X else k)
                        add_face(voxels, image, (x, y0 + j, z), face, (u0 + k, v0 + j))
            elif face in (TOP, BOTTOM):
                for k in range(depth):
                    for i in range(width):
                        y = y0 if face == TOP else y0 + height - 1
                        z = z0 + (depth - 1 - k if face == TOP else k)
                        add_face(voxels, image, (x0 + i, y, z), face, (u0 + i, v0 + k))

    # Drop faces shared by neighboring cells. This preserves the closed outer shell
    # while avoiding coplanar internal quads during native entity rendering.
    neighbors = [(-1, 0, 0), (1, 0, 0), (0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1)]
    for coordinate, voxel in voxels.items():
        for face, (dx, dy, dz) in enumerate(neighbors):
            neighbor = (coordinate[0] + dx, coordinate[1] + dy, coordinate[2] + dz)
            if neighbor in voxels:
                voxel[0] &= ~(1 << face)
                voxel[face + 1] = 0

    ordered = sorted(
        ((coordinate, voxel) for coordinate, voxel in voxels.items() if voxel[0]),
        key=lambda item: (morton(item[0][0] + 8, item[0][1] + 8, item[0][2] + 4), item[0]),
    )
    output_path.parent.mkdir(parents=True, exist_ok=True)
    with output_path.open("wb") as out:
        out.write(struct.pack("<4sI", b"SDV1", len(ordered)))
        for (x, y, z), (mask, *colors) in ordered:
            rgb = []
            for color in colors:
                rgb.extend(((color >> 16) & 255, (color >> 8) & 255, color & 255))
            out.write(RECORD.pack(x, y, z, mask, *rgb))
    return len(ordered)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("skin", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    count = build(args.skin, args.output)
    print(f"wrote {count} base-skin surface voxels to {args.output}")


if __name__ == "__main__":
    main()
