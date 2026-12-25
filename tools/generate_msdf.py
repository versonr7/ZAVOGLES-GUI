#!/usr/bin/env python3
import os
import numpy as np
from PIL import Image, ImageDraw, ImageFont

FONT_PATH = "tools/IBM_Plex_Sans_Arabic/IBMPlexSansArabic-Regular.ttf"
ATLAS_SIZE = 1024
FONT_SIZE = 60
GLYPHS_PER_ROW = 10
START_CHAR, END_CHAR = 32, 127
OUTPUT_DIR = "assets"
DISTANCE_RANGE = 6
PADDING = 6


def compute_sdf(coverage: np.ndarray, dist_range: float) -> np.ndarray:
    """Sub-pixel anti-aliased SDF (eliminates 1-bit staircase jaggedness)."""
    h, w = coverage.shape
    inside = coverage > 0.5
    padded = np.pad(inside, 1, mode="constant", constant_values=False)
    aa_edge = (coverage > 0.02) & (coverage < 0.98)
    topo_edge = (
        (padded[1:-1, 1:-1] != padded[:-2, 1:-1])
        | (padded[1:-1, 1:-1] != padded[2:, 1:-1])
        | (padded[1:-1, 1:-1] != padded[1:-1, :-2])
        | (padded[1:-1, 1:-1] != padded[1:-1, 2:])
    )
    edge_mask = aa_edge | topo_edge
    edge_y, edge_x = np.nonzero(edge_mask)
    if edge_y.size == 0:
        return np.zeros((h, w), dtype=np.float32)

    gy, gx = np.mgrid[0:h, 0:w].astype(np.float32)
    ey = edge_y.astype(np.float32)
    ex = edge_x.astype(np.float32)
    ecov = coverage[edge_y, edge_x].astype(np.float32)

    # Exact distance to nearest sub-pixel edge (using coverage fraction offset)
    dy = gy[:, :, None] - ey[None, None, :]
    dx = gx[:, :, None] - ex[None, None, :]
    base_dist = np.sqrt(dx * dx + dy * dy)
    offset = np.abs(ecov - 0.5)[None, None, :]
    min_dist = np.min(base_dist + offset, axis=2)

    signed = np.where(inside, min_dist, -min_dist)
    # Preserve smooth sub-pixel coverage right on the boundary pixels
    signed = np.where(aa_edge, (coverage - 0.5), signed)
    return np.clip(0.5 + signed / (2.0 * dist_range), 0.0, 1.0)


def generate_glyph(char: str, font, cell_w: int, cell_h: int, top_ref: int):
    img = Image.new("L", (cell_w, cell_h), 0)
    draw = ImageDraw.Draw(img)

    raw_bbox = draw.textbbox((0, 0), char, font=font)
    tw = raw_bbox[2] - raw_bbox[0]
    th = raw_bbox[3] - raw_bbox[1]

    if tw <= 0 or th <= 0:
        return np.zeros((cell_h, cell_w, 4), dtype=np.uint8), None

    ox = (cell_w - tw) // 2 - raw_bbox[0]
    oy = top_ref
    draw.text((ox, oy), char, font=font, fill=255)

    bbox = draw.textbbox((ox, oy), char, font=font)
    arr = np.array(img, dtype=np.float32) / 255.0
    sdf = compute_sdf(arr, DISTANCE_RANGE)

    alpha = np.full_like(sdf, 1.0)
    rgba = np.stack([sdf, sdf, sdf, alpha], axis=-1)
    rgba_u8 = np.clip(rgba * 255.0, 0, 255).astype(np.uint8)
    return rgba_u8, (bbox, tw, th)


def main():
    os.makedirs(OUTPUT_DIR, exist_ok=True)
    os.makedirs(os.path.join(OUTPUT_DIR, "..", "za-app", "src"), exist_ok=True)

    font = ImageFont.truetype(FONT_PATH, FONT_SIZE)
    ascent, descent = font.getmetrics()
    cell_w = ATLAS_SIZE // GLYPHS_PER_ROW
    cell_h = ATLAS_SIZE // GLYPHS_PER_ROW
    top_ref = max(PADDING, (cell_h - (ascent + descent)) // 2)

    atlas = np.zeros((ATLAS_SIZE, ATLAS_SIZE, 4), dtype=np.uint8)
    glyph_data = []

    for i, code in enumerate(range(START_CHAR, END_CHAR)):
        ch = chr(code)
        col, row = i % GLYPHS_PER_ROW, i // GLYPHS_PER_ROW
        cx, cy = col * cell_w, row * cell_h

        cell_img, info = generate_glyph(ch, font, cell_w, cell_h, top_ref)
        atlas[cy : cy + cell_h, cx : cx + cell_w] = cell_img

        if info is not None:
            (x0, y0, x1, y1), tw, th = info
            px0 = max(0, x0 - PADDING)
            py0 = max(0, y0 - PADDING)
            px1 = min(cell_w, x1 + PADDING)
            py1 = min(cell_h, y1 + PADDING)

            uv_x = (cx + px0) / ATLAS_SIZE
            uv_y = (cy + py0) / ATLAS_SIZE
            uv_w = (px1 - px0) / ATLAS_SIZE
            uv_h = (py1 - py0) / ATLAS_SIZE

            width = float(px1 - px0)
            height = float(py1 - py0)
            x_offset = -float(PADDING)
            y_offset = float(py0 - top_ref)
            advance = float(font.getlength(ch))
        else:
            uv_x = uv_y = uv_w = uv_h = 0.0
            width = height = x_offset = y_offset = 0.0
            advance = float(font.getlength(ch)) if ch == " " else cell_w * 0.35

        glyph_data.append(
            {
                "char": ch,
                "uv_x": uv_x,
                "uv_y": uv_y,
                "uv_w": uv_w,
                "uv_h": uv_h,
                "width": width,
                "height": height,
                "advance": advance,
                "x_offset": x_offset,
                "y_offset": y_offset,
            }
        )

    with open(os.path.join(OUTPUT_DIR, "font_msdf.rgba"), "wb") as f:
        f.write(atlas.tobytes())

    rust_path = os.path.join(OUTPUT_DIR, "..", "za-app", "src", "glyphs_msdf.rs")
    with open(rust_path, "w") as f:
        f.write("// Auto-generated SDF Glyphs\nuse za_gles::font::Glyph;\n\n")
        f.write(f"pub const FONT_GLYPHS: [Option<Glyph>; {len(glyph_data)}] = [\n")
        for g in glyph_data:
            f.write(f"    // {repr(g['char'])}\n    Some(Glyph {{\n")
            f.write(
                f"        uv_x: {g['uv_x']:.6}f32, uv_y: {g['uv_y']:.6}f32, uv_w: {g['uv_w']:.6}f32, uv_h: {g['uv_h']:.6}f32,\n"
            )
            f.write(
                f"        width: {g['width']:.1f}f32, height: {g['height']:.1f}f32,\n"
            )
            f.write(
                f"        advance: {g['advance']:.1f}f32, x_offset: {g['x_offset']:.1f}f32, y_offset: {g['y_offset']:.1f}f32,\n"
            )
            f.write("    }),\n")
        f.write("];\n")

    print("✅ Saved 1024x1024 font_msdf.rgba and za-app/src/glyphs_msdf.rs")


if __name__ == "__main__":
    main()