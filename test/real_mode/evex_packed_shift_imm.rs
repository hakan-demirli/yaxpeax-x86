use yaxpeax_x86::real_mode::InstDecoder;

use super::test_display_under;

#[test]
fn evex_66_0f_73_decodes_in_real_mode() {
    let decoder = InstDecoder::minimal().with_avx512();
    test_display_under(
        &decoder,
        &[0x62, 0xf1, 0x75, 0x08, 0x73, 0xda, 0x10],
        "vpsrldq xmm1, xmm2, 0x10",
    );
}

#[test]
fn evex_66_0f_73_rejects_unavailable_extended_registers() {
    let decoder = InstDecoder::minimal().with_avx512();
    for bytes in [
        &[0x62, 0xf1, 0xf5, 0xa5, 0x73, 0xfa, 0x20][..],
        &[0x62, 0xd1, 0xf5, 0xad, 0x73, 0xfa, 0x20][..],
    ] {
        assert!(decoder.decode_slice(bytes).is_err(), "decoded {:02x?}", bytes);
    }
}
