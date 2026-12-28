//! The embedded STM database must be the tar layout `rlvgl-creator` reads
//! (`mcu/<MCU>.json`, `boards/`, `ip.json`). CREATOR ERRATA-002: the pipeline
//! once packed a flat text blob instead, and 0.2.0 shipped it. Run after
//! `scripts/stm32_afdb_pipeline.sh`, which calls this test on the new asset.

/// Entry names of a ustar/GNU tar archive, read header by header.
fn tar_names(data: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut offset = 0;
    while offset + 512 <= data.len() {
        let header = &data[offset..offset + 512];
        if header.iter().all(|&b| b == 0) {
            break;
        }
        let field = |range: core::ops::Range<usize>| {
            let raw = &header[range];
            let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
            String::from_utf8_lossy(&raw[..end]).into_owned()
        };
        let prefix = field(345..500);
        let name = field(0..100);
        names.push(if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        });
        let size_text = field(124..136);
        let size = usize::from_str_radix(size_text.trim(), 8).expect("octal entry size");
        offset += 512 + size.div_ceil(512) * 512;
    }
    names
}

#[test]
fn embedded_database_is_the_tar_layout_the_creator_reads() {
    let data = zstd::decode_all(rlvgl_chips_stm::raw_db()).expect("zstd database");
    assert_eq!(
        data.get(257..262),
        Some(b"ustar".as_slice()),
        "embedded STM database is not a tar archive (CREATOR ERRATA-002); \
         first bytes: {:?}",
        &data[..data.len().min(24)]
    );
    let names = tar_names(&data);
    assert!(
        names.iter().any(|n| n.ends_with("mcu/STM32H747XIHx.json")),
        "embedded STM database lacks mcu/STM32H747XIHx.json ({} entries)",
        names.len()
    );
    assert!(
        names.iter().any(|n| n.ends_with("ip.json")),
        "embedded STM database lacks ip.json"
    );
}
