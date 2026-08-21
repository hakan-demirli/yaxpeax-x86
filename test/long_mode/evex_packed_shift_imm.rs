use yaxpeax_arch::{Decoder, U8Reader};
use yaxpeax_x86::long_mode::InstDecoder;

use super::{test_display_under, test_invalid_under};

fn test_evex(bytes: &[u8], expected: &'static str) {
    let decoder = InstDecoder::minimal().with_avx512();
    test_display_under(&decoder, bytes, expected);
    test_display_under(&InstDecoder::default(), bytes, expected);
}

#[test]
fn evex_66_0f_73_decodes_w_and_group_variants() {
    test_evex(
        &[0x62, 0xf1, 0xf5, 0x08, 0x73, 0xd2, 0x11],
        "vpsrlq xmm1, xmm2, 0x11",
    );
    test_evex(
        &[0x62, 0xf1, 0xf5, 0x28, 0x73, 0xda, 0x22],
        "vpsrldq ymm1, ymm2, 0x22",
    );
    test_evex(
        &[0x62, 0xf1, 0xf5, 0x48, 0x73, 0xf2, 0x33],
        "vpsllq zmm1, zmm2, 0x33",
    );
    test_evex(
        &[0x62, 0xf1, 0xf5, 0xcd, 0x73, 0xfa, 0x44],
        "vpslldq zmm1{k5}{z}, zmm2, 0x44",
    );
    test_evex(
        &[0x62, 0xf1, 0x75, 0x08, 0x73, 0xda, 0x55],
        "vpsrldq xmm1, xmm2, 0x55",
    );
    test_evex(
        &[0x62, 0xf1, 0x75, 0x28, 0x73, 0xfa, 0x66],
        "vpslldq ymm1, ymm2, 0x66",
    );
    test_evex(
        &[0x62, 0xb1, 0xf5, 0x45, 0x73, 0xd2, 0x77],
        "vpsrlq zmm17{k5}, zmm18, 0x77",
    );
}

#[test]
fn evex_66_0f_73_decodes_memory_and_compressed_displacement() {
    let bytes = [0x62, 0xf1, 0xf5, 0x4d, 0x73, 0x7a, 0x01, 0x7f];
    test_evex(&bytes, "vpslldq zmm1{k5}, zmmword [rdx + 0x40], 0x7f");

    let decoder = InstDecoder::minimal().with_avx512();
    let mut reader = U8Reader::new(&bytes);
    let instruction = decoder.decode(&mut reader).unwrap();
    assert_eq!(
        instruction.mem_size().and_then(|size| size.bytes_size()),
        Some(64)
    );
}

#[test]
fn evex_66_0f_73_rejects_invalid_groups_and_reserved_fields() {
    let decoder = InstDecoder::minimal().with_avx512();
    for group in [0, 1, 4, 5] {
        let modrm = 0xc2 | (group << 3);
        test_invalid_under(&decoder, &[0x62, 0xf1, 0xf5, 0x08, 0x73, modrm, 0x01]);
    }
    for group in [0, 1, 2, 4, 5, 6] {
        let modrm = 0xc2 | (group << 3);
        test_invalid_under(&decoder, &[0x62, 0xf1, 0x75, 0x08, 0x73, modrm, 0x01]);
    }

    test_invalid_under(&decoder, &[0x62, 0xf1, 0xf5, 0x18, 0x73, 0xd2, 0x01]);
    test_invalid_under(&decoder, &[0x62, 0xf1, 0xf5, 0x88, 0x73, 0xd2, 0x01]);
    test_invalid_under(&decoder, &[0x62, 0xf1, 0xf5, 0x68, 0x73, 0xd2, 0x01]);
    test_invalid_under(&decoder, &[0x62, 0x71, 0xf5, 0x08, 0x73, 0xd2, 0x01]);
    test_invalid_under(&decoder, &[0x62, 0xe1, 0xf5, 0x08, 0x73, 0xd2, 0x01]);
}
