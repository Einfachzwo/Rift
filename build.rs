include!("src/glyph.rs");
fn main() {
    println!("cargo:rerun-if-changed=src/glyph.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("rift.ico");
    let sizes = [16i32, 24, 32, 48, 64, 128];
    let mut ico = vec![0u8, 0, 1, 0, sizes.len() as u8, 0];
    let mut data = Vec::new();
    for s in sizes {
        let start = data.len();
        for n in [40, s, s * 2, 0x200001, 0, s * s * 4, 0, 0, 0, 0] {
            data.extend(n.to_le_bytes());
        }
        let rgba = glyph(s, false);
        for row in rgba.chunks_exact(4 * s as usize).rev() {
            for c in row.as_chunks::<4>().0 {
                data.extend([c[2], c[1], c[0], c[3]]);
            }
        }
        data.resize(data.len() + (((s + 31) / 32) * 4 * s) as usize, 0);
        ico.extend([s as u8, s as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend(((data.len() - start) as u32).to_le_bytes());
        ico.extend(((6 + 16 * sizes.len() + start) as u32).to_le_bytes());
    }
    ico.extend(data);
    std::fs::write(&path, ico).unwrap();
    tauri_winres::WindowsResource::new()
        .set_icon(path.to_str().unwrap())
        .set("ProductName", "Rift")
        .set("FileDescription", "Rift • Instant Replay")
        .compile()
        .unwrap();
}
