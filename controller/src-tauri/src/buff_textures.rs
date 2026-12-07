use crate::config::KqModSettings;
use std::collections::BTreeMap;

/// 5x7 bold uppercase bitmap glyphs for floating D2R Buff indicator textures
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b01111],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01111, 0b10000, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        _ => [0; 7],
    }
}

fn to_rgb565(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3)
}

/// Compress a 4x4 RGBA block into 16-byte BC3 (DXT5) matching D2R's additive-blended buff textures
fn encode_bc3_block(rgba: &[u8], stride_px: usize, bx: usize, by: usize) -> [u8; 16] {
    let mut block_out = [0u8; 16];
    // Alpha block: opaque 255 (JCY buff particles use additive blending where black RGB = transparent)
    block_out[0] = 255;
    block_out[1] = 255;
    block_out[2] = 0x49;
    block_out[3] = 0x92;
    block_out[4] = 0x24;
    block_out[5] = 0x49;
    block_out[6] = 0x92;
    block_out[7] = 0x24;

    // Find brightest and darkest pixels in the 4x4 block
    let mut min_lum = 255u32 * 3;
    let mut max_lum = 0u32;
    let mut min_rgb = (0u8, 0u8, 0u8);
    let mut max_rgb = (0u8, 0u8, 0u8);
    let mut pixels = [(0u8, 0u8, 0u8); 16];

    for py in 0..4 {
        for px in 0..4 {
            let x = (bx * 4 + px).min(stride_px - 1);
            let y = (by * 4 + py).min(stride_px - 1);
            let off = (y * stride_px + x) * 4;
            let (r, g, b) = (rgba[off], rgba[off + 1], rgba[off + 2]);
            pixels[py * 4 + px] = (r, g, b);
            let lum = r as u32 + g as u32 + b as u32;
            if lum < min_lum {
                min_lum = lum;
                min_rgb = (r, g, b);
            }
            if lum > max_lum {
                max_lum = lum;
                max_rgb = (r, g, b);
            }
        }
    }

    let c0 = to_rgb565(max_rgb.0, max_rgb.1, max_rgb.2);
    let c1 = to_rgb565(min_rgb.0, min_rgb.1, min_rgb.2);

    if c0 == c1 {
        block_out[8..10].copy_from_slice(&c0.to_le_bytes());
        block_out[10..12].copy_from_slice(&c1.to_le_bytes());
        // All indices = 0 (or 2 = 0xaaaaaaaa if black)
        let bits: u32 = if c0 == 0 { 0xaaaa_aaaa } else { 0 };
        block_out[12..16].copy_from_slice(&bits.to_le_bytes());
        return block_out;
    }

    // Ensure c0 > c1 for 4-color BC1/BC3 interpolation mode
    let (hi_c, lo_c, hi_rgb, lo_rgb) = if c0 > c1 {
        (c0, c1, max_rgb, min_rgb)
    } else {
        (c1, c0, min_rgb, max_rgb)
    };

    let pal = [
        (hi_rgb.0 as i32, hi_rgb.1 as i32, hi_rgb.2 as i32),
        (lo_rgb.0 as i32, lo_rgb.1 as i32, lo_rgb.2 as i32),
        (
            (2 * hi_rgb.0 as i32 + lo_rgb.0 as i32) / 3,
            (2 * hi_rgb.1 as i32 + lo_rgb.1 as i32) / 3,
            (2 * hi_rgb.2 as i32 + lo_rgb.2 as i32) / 3,
        ),
        (
            (hi_rgb.0 as i32 + 2 * lo_rgb.0 as i32) / 3,
            (hi_rgb.1 as i32 + 2 * lo_rgb.1 as i32) / 3,
            (hi_rgb.2 as i32 + 2 * lo_rgb.2 as i32) / 3,
        ),
    ];

    let mut bits: u32 = 0;
    for (i, &(r, g, b)) in pixels.iter().enumerate() {
        let mut best_idx = 0u32;
        let mut best_dist = i32::MAX;
        for (pi, &(pr, pg, pb)) in pal.iter().enumerate() {
            let dr = r as i32 - pr;
            let dg = g as i32 - pg;
            let db = b as i32 - pb;
            let dist = dr * dr + dg * dg + db * db;
            if dist < best_dist {
                best_dist = dist;
                best_idx = pi as u32;
            }
        }
        bits |= best_idx << (i * 2);
    }

    block_out[8..10].copy_from_slice(&hi_c.to_le_bytes());
    block_out[10..12].copy_from_slice(&lo_c.to_le_bytes());
    block_out[12..16].copy_from_slice(&bits.to_le_bytes());
    block_out
}

fn downsample_2x(src: &[u8], size: usize) -> Vec<u8> {
    let half = (size / 2).max(1);
    let mut dst = vec![0u8; half * half * 4];
    for y in 0..half {
        for x in 0..half {
            let mut sum = [0u32; 4];
            for dy in 0..2 {
                for dx in 0..2 {
                    let sx = (x * 2 + dx).min(size - 1);
                    let sy = (y * 2 + dy).min(size - 1);
                    let off = (sy * size + sx) * 4;
                    for c in 0..4 {
                        sum[c] += src[off + c] as u32;
                    }
                }
            }
            let doff = (y * half + x) * 4;
            for c in 0..4 {
                dst[doff + c] = (sum[c] / 4) as u8;
            }
        }
    }
    dst
}

/// Render a razor-sharp 512x512 D2R BC3 `.texture` file (8 mip levels) matching battle_orders.texture's exact clarity & size.
/// IMPORTANT: D2R's `vfx2` particle shader uses `AlphaMask.Mask` on the RED channel of `__sampler_0`,
/// so every color MUST keep a high Red channel (R >= 220..255) for crisp full visibility!
pub fn render_buff_label_texture(label: &str, rgb: (u8, u8, u8), band_y_frac: f32) -> Vec<u8> {
    let size: usize = 512;
    let mut canvas = vec![0u8; size * size * 4];
    for i in (3..canvas.len()).step_by(4) {
        canvas[i] = 255;
    }

    let chars: Vec<char> = label.chars().collect();
    let n = chars.len().max(1);
    // Match battle_orders.texture's bold proportions (~17.5% height = ~91px tall on 512x512)
    let cell_w: usize = match n {
        1..=3 => 14,
        4 => 12,
        _ => 10,
    };
    let cell_h: usize = 13;
    let gap: usize = cell_w + 4;
    let total_w = n * (5 * cell_w) + (n - 1) * gap;
    let total_h = 7 * cell_h;

    let start_x = (size.saturating_sub(total_w)) / 2;
    let start_y = ((size as f32 * band_y_frac) as usize).min(size.saturating_sub(total_h + 12));

    // Crisp solid bold strokes (no dim blur halo!)
    let mut mask = vec![0u8; size * size];
    for (ci, &ch) in chars.iter().enumerate() {
        let g = glyph_5x7(ch);
        let ox = start_x + ci * (5 * cell_w + gap);
        for (row, &bits) in g.iter().enumerate() {
            for col in 0..5 {
                if (bits & (1 << (4 - col))) != 0 {
                    let x0 = ox + col * cell_w;
                    let y0 = start_y + row * cell_h;
                    for dy in 0..(cell_h + 2) {
                        for dx in 0..(cell_w + 2) {
                            let x = x0 + dx;
                            let y = y0 + dy;
                            if x < size && y < size {
                                mask[y * size + x] = 255;
                            }
                        }
                    }
                }
            }
        }
    }

    for y in 0..size {
        for x in 0..size {
            let idx = y * size + x;
            if mask[idx] > 0 {
                let off = idx * 4;
                canvas[off] = rgb.0;
                canvas[off + 1] = rgb.1;
                canvas[off + 2] = rgb.2;
            }
        }
    }

    // Build 8 mip levels: 512, 256, 128, 64, 32, 16, 8, 4
    let mips: usize = 8;
    let mut mip_blobs: Vec<Vec<u8>> = Vec::with_capacity(mips);
    let mut cur_rgba = canvas;
    let mut cur_size = size;

    for _ in 0..mips {
        let blocks_side = (cur_size / 4).max(1);
        let mut blob = Vec::with_capacity(blocks_side * blocks_side * 16);
        for by in 0..blocks_side {
            for bx in 0..blocks_side {
                blob.extend_from_slice(&encode_bc3_block(&cur_rgba, cur_size, bx, by));
            }
        }
        mip_blobs.push(blob);
        if cur_size > 4 {
            cur_rgba = downsample_2x(&cur_rgba, cur_size);
            cur_size /= 2;
        }
    }

    // Assemble exact D2R .texture binary (magic 0x2845443c, fmt=61 BC3, relative mip offsets)
    let header_len = 36 + mips * 8;
    let data_len: usize = mip_blobs.iter().map(|b| b.len()).sum();
    let mut out = Vec::with_capacity(header_len + data_len);

    out.extend_from_slice(&0x2845_443Cu32.to_le_bytes());
    out.extend_from_slice(&61u16.to_le_bytes()); // BC3 / DXT5
    out.push(2u8); // version
    out.push(mips as u8); // flags = mip count
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes()); // depth
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(mips as u32).to_le_bytes());
    out.extend_from_slice(&4u32.to_le_bytes()); // comp

    let mut cur_data_pos = header_len;
    for (m, blob) in mip_blobs.iter().enumerate() {
        let rel_field_pos = 36 + m * 8 + 4;
        let rel_offset = (cur_data_pos - rel_field_pos) as u32;
        out.extend_from_slice(&(blob.len() as u32).to_le_bytes());
        out.extend_from_slice(&rel_offset.to_le_bytes());
        cur_data_pos += blob.len();
    }

    for blob in mip_blobs {
        out.extend_from_slice(&blob);
    }

    out
}

/// Emit razor-sharp 512x512 high-R-channel floating BC3 `.texture` labels for all enabled Buff overlays.
/// Mutually exclusive buffs share the exact same vertical row (`band_y`), while independent buffs stack cleanly upward:
///   Row 1 (bottom, above head): 0.74   |  Row 2: 0.54   |  Row 3: 0.34   |  Row 4 (top): 0.14
pub fn generate_missing_buff_textures(
    settings: &KqModSettings,
    out: &mut BTreeMap<String, Vec<u8>>,
) {
    let mut emit = |rel: &str, label: &str, rgb: (u8, u8, u8), band_y: f32| {
        let key = format!("data/hd/vfx2/textures/{}", rel);
        out.entry(key)
            .or_insert_with(|| render_buff_label_texture(label, rgb, band_y));
    };

    // NOTE: All RGB colors keep R >= 220 so D2R's AlphaMask.Mask (Red channel) stays near-100% opaque like BO's HP+!
    if settings.buff_barb_warcries {
        emit("barbarian/frenzy.texture", "FRZ+", (255, 110, 45), 0.74);
    }

    if settings.buff_sorc_armors_es {
        // Mutually exclusive 3 Cold Armors share Row 1 (0.74) — vivid bright ice-white-cyan with high R=225
        emit("sorceress/frozen_armor.texture", "ICE1", (225, 250, 255), 0.74);
        emit("sorceress/shiver_armor.texture", "ICE2", (225, 250, 255), 0.74);
        emit("sorceress/chilling_armor.texture", "ICE3", (225, 250, 255), 0.74);
        // Independent buffs stack upward cleanly: ES+ (Row 2) -> FIRE+ (Row 3) -> TS+ (Row 4)
        emit("sorceress/energy_shield.texture", "ES+", (230, 210, 255), 0.54);
        emit("sorceress/enchant.texture", "FIRE+", (255, 150, 40), 0.34);
        emit("sorceress/thunder_storm.texture", "TS+", (255, 245, 70), 0.14);
    }

    if settings.buff_sin_fade_bos {
        // Mutually exclusive Fade / Burst of Speed share Row 1 (0.74)
        emit("assassin/fade.texture", "FADE", (235, 175, 255), 0.74);
        emit("assassin/quickness.texture", "BOS+", (255, 225, 75), 0.74);
    }

    if settings.buff_sin_ma_charges {
        // 1/2/3 charges per skill are mutually exclusive and share the same slot; skills stack cleanly upward
        emit("assassin/phoenix_strike_1.texture", "P1", (255, 240, 120), 0.54);
        emit("assassin/phoenix_strike_2.texture", "P2", (255, 240, 120), 0.54);
        emit("assassin/phoenix_strike_3.texture", "P3", (255, 240, 120), 0.54);
        emit("assassin/fist_of_fire_1.texture", "F1", (255, 110, 45), 0.34);
        emit("assassin/fist_of_fire_2.texture", "F2", (255, 110, 45), 0.34);
        emit("assassin/fist_of_fire_3.texture", "F3", (255, 110, 45), 0.34);
        emit("assassin/claws_of_thunder_1.texture", "L1", (255, 245, 75), 0.14);
        emit("assassin/claws_of_thunder_2.texture", "L2", (255, 245, 75), 0.14);
        emit("assassin/claws_of_thunder_3.texture", "L3", (255, 245, 75), 0.14);
        // Secondary column (center x=126, z=126) for Ice / Tiger / Cobra charges
        emit("assassin/blades_of_ice_1.texture", "C1", (225, 250, 255), 0.54);
        emit("assassin/blades_of_ice_2.texture", "C2", (225, 250, 255), 0.54);
        emit("assassin/blades_of_ice_3.texture", "C3", (225, 250, 255), 0.54);
        emit("assassin/tiger_strike_1.texture", "T1", (255, 175, 55), 0.34);
        emit("assassin/tiger_strike_2.texture", "T2", (255, 175, 55), 0.34);
        emit("assassin/tiger_strike_3.texture", "T3", (255, 175, 55), 0.34);
        emit("assassin/cobra_strike_1.texture", "S1", (220, 255, 145), 0.14);
        emit("assassin/cobra_strike_2.texture", "S2", (220, 255, 145), 0.14);
        emit("assassin/cobra_strike_3.texture", "S3", (220, 255, 145), 0.14);
    }

    if settings.buff_necro_bone_armor {
        emit("necro/bone_armor.texture", "BONE+", (252, 248, 232), 0.74);
    }

    if settings.buff_druid_forms_armor {
        emit("druid/cyclone_armor.texture", "CYC+", (225, 250, 255), 0.74);
        // Mutually exclusive Feral Rage 1..5 share Row 2 (0.54)
        emit("druid/feralrage_1.texture", "R1", (255, 85, 85), 0.54);
        emit("druid/feralrage_2.texture", "R2", (255, 85, 85), 0.54);
        emit("druid/feralrage_3.texture", "R3", (255, 85, 85), 0.54);
        emit("druid/feralrage_4.texture", "R4", (255, 85, 85), 0.54);
        emit("druid/feralrage_5.texture", "R5", (255, 85, 85), 0.54);
        // Mutually exclusive Bear / Wolf forms share Row 3 (0.34)
        emit("druid/mark_bear.texture", "BEAR", (255, 180, 65), 0.34);
        emit("druid/mark_wolf.texture", "WOLF", (225, 255, 165), 0.34);
    }

    if settings.buff_warlock_native {
        emit("warlock/psychic_ward.texture", "PW+", (235, 165, 255), 0.74);
        emit("warlock/consume.texture", "CON+", (255, 115, 215), 0.54);
        emit("warlock/eldritch_blast.texture", "EB+", (225, 255, 155), 0.34);
        emit("warlock/engorge.texture", "ENG+", (255, 95, 95), 0.14);
    }
}
