use std::fs;
use std::io::Write;
use std::path::Path;

fn main() {
    let out = Path::new("assets/tray.ico");
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).expect("create assets/");
    }
    // Always recreate the tray icon to ensure the beautiful gamepad pixel art is built.
    write_controller_ico(out).expect("write tray.ico");

    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        use embed_manifest::manifest::{DpiAwareness, Setting};
        // The GUI uses a fixed-pixel nwd layout; declare DPI-unaware + GDI scaling so
        // Windows bitmap-stretches the whole window rather than leaving it tiny on hi-DPI.
        embed_manifest::embed_manifest(
            embed_manifest::new_manifest("SteamControllerDSU")
                .dpi_awareness(DpiAwareness::Unaware)
                .gdi_scaling(Setting::Enabled),
        )
        .expect("embed manifest");

        // Compile and embed the RC resource file containing the executable icon.
        embed_resource::compile("SteamControllerDSU.rc", embed_resource::NONE);
    }

    println!("cargo:rerun-if-changed=build.rs");
}

fn write_controller_ico(path: &Path) -> std::io::Result<()> {
    let grid = [
        "................",
        "..BBBBBBBBBBBB..",
        ".BGGGGGGGGGGGGB.",
        "BGGLLLGGGGLLLGGB",
        "BGLCSLGGGGLCSLGB",
        "BGLCSLGGGGLCSLGB",
        "BGGLLLGGGGLLLGGB",
        "BGGGGGGCCGGGGGGB",
        "BGGGGGCCSCGGGGGB",
        "BGGGGGGCCGGGGGGB",
        ".BGGGGGGGGGGGGB.",
        ".BGGGBBBBBBGGGB.",
        "..BGBB....BBGB..",
        "...BB......BB...",
        "................",
        "................",
    ];

    let mut f = fs::File::create(path)?;
    let size = 16u32;
    let xor_size = size * size * 4;
    let row_bytes = size.div_ceil(32) * 4;
    let and_size = row_bytes * size;
    let bmp_size = 40 + xor_size + and_size;

    // ICO Header
    f.write_all(&[0, 0, 1, 0, 1, 0])?;
    // ICO Directory Entry
    f.write_all(&[size as u8, size as u8, 0, 0, 1, 0, 32, 0])?;
    f.write_all(&bmp_size.to_le_bytes())?;
    f.write_all(&22u32.to_le_bytes())?;

    // BMP Header (BITMAPINFOHEADER)
    f.write_all(&40u32.to_le_bytes())?;
    f.write_all(&(size as i32).to_le_bytes())?;
    f.write_all(&((size * 2) as i32).to_le_bytes())?; // Height is doubled in ICO
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&32u16.to_le_bytes())?;
    f.write_all(&0u32.to_le_bytes())?;
    f.write_all(&0u32.to_le_bytes())?;
    f.write_all(&0i32.to_le_bytes())?;
    f.write_all(&0i32.to_le_bytes())?;
    f.write_all(&0u32.to_le_bytes())?;
    f.write_all(&0u32.to_le_bytes())?;

    // Pixel data (XOR mask) in BGRA format
    // Iterating bottom-up because BMP is stored bottom-up
    for y in (0..16).rev() {
        let row_str = grid[y];
        for c in row_str.chars() {
            let color = match c {
                'B' => [20, 17, 15, 255],    // Dark Border (BGRA)
                'G' => [54, 47, 43, 255],    // Body Gray (BGRA)
                'L' => [84, 75, 70, 255],    // Rim Gray (BGRA)
                'C' => [255, 180, 0, 255],   // Cyan Glow (BGRA)
                'S' => [255, 220, 130, 255], // Highlight Cyan (BGRA)
                _ => [0, 0, 0, 0],           // Transparent
            };
            f.write_all(&color)?;
        }
    }

    // AND mask (0s because alpha channel handles transparency)
    for _ in 0..and_size {
        f.write_all(&[0u8])?;
    }

    Ok(())
}
