use yaxpeax_x86::long_mode::{InstDecoder, Opcode, Operand, RegSpec};

fn decode(bytes: &[u8]) -> yaxpeax_x86::long_mode::Instruction {
    InstDecoder::minimal().with_apx().decode_slice(bytes).unwrap()
}

fn assert_regs(inst: &yaxpeax_x86::long_mode::Instruction, expected: &[RegSpec]) {
    assert_eq!(inst.operand_count() as usize, expected.len());
    for (index, expected) in expected.iter().enumerate() {
        assert_eq!(inst.operand(index as u8), Operand::Register { reg: *expected });
    }
}

fn reg_num(operand: Operand) -> u8 {
    match operand {
        Operand::Register { reg } => reg.num(),
        other => panic!("expected register, got {:?}", other),
    }
}

#[test]
fn binary_nd_nf_promoted_and_widths() {
    let add = decode(&[0x62, 0xf4, 0xbc, 0x1c, 0x01, 0xd8]);
    assert_eq!(add.opcode(), Opcode::ADD_NDD);
    assert!(add.nd());
    assert!(add.nf());
    assert_regs(&add, &[RegSpec::r8(), RegSpec::rax(), RegSpec::rbx()]);

    let promoted = decode(&[0x62, 0xf4, 0xfc, 0x08, 0x29, 0xd8]);
    assert_eq!(promoted.opcode(), Opcode::SUB_NDD);
    assert!(!promoted.nd());
    assert!(!promoted.nf());
    assert_regs(&promoted, &[RegSpec::rax(), RegSpec::rbx()]);

    assert_regs(&decode(&[0x62, 0xf4, 0x7d, 0x18, 0x09, 0xc0]),
                &[RegSpec::ax(), RegSpec::ax(), RegSpec::ax()]);
    assert_eq!(decode(&[0x62, 0xf4, 0x3c, 0x18, 0x20, 0xc0]).operand(0),
               Operand::Register { reg: RegSpec::r8b() });
}

#[test]
fn binary_families_and_directions() {
    let cases = [
        (0x00, Opcode::ADD_NDD), (0x08, Opcode::OR_NDD),
        (0x10, Opcode::ADC_NDD), (0x18, Opcode::SBB_NDD),
        (0x20, Opcode::AND_NDD), (0x28, Opcode::SUB_NDD),
        (0x30, Opcode::XOR_NDD),
    ];
    for (opcode, expected) in cases {
        let inst = decode(&[0x62, 0xf4, 0x3c, 0x18, opcode, 0xc3]);
        assert_eq!(inst.opcode(), expected);
        assert_eq!(inst.operand(0), Operand::Register { reg: RegSpec::r8b() });
        assert_eq!(reg_num(inst.operand(1)), 3);
        assert_eq!(reg_num(inst.operand(2)), 0);
        let reverse = decode(&[0x62, 0xf4, 0x3c, 0x18, opcode + 2, 0xc3]);
        assert_eq!(reg_num(reverse.operand(1)), 0);
        assert_eq!(reg_num(reverse.operand(2)), 3);
    }
}

#[test]
fn immediate_shift_double_shift_unary_and_imul() {
    let immediate = decode(&[0x62, 0xf4, 0xbc, 0x18, 0x83, 0xc0, 0xf8]);
    assert_eq!(immediate.opcode(), Opcode::ADD_NDD);
    assert_eq!(immediate.operand(2), Operand::ImmediateI8 { imm: -8 });

    let shift = decode(&[0x62, 0xf4, 0xbc, 0x18, 0xd3, 0xe8]);
    assert_eq!(shift.opcode(), Opcode::SHR_NDD);
    assert_eq!(shift.operand(2), Operand::Register { reg: RegSpec::cl() });

    let shift_opcodes = [
        Opcode::ROL_NDD, Opcode::ROR_NDD, Opcode::RCL_NDD, Opcode::RCR_NDD,
        Opcode::SHL_NDD, Opcode::SHR_NDD, Opcode::SHL_NDD, Opcode::SAR_NDD,
    ];
    for (group, opcode) in shift_opcodes.iter().enumerate() {
        let inst = decode(&[0x62, 0xf4, 0xbc, 0x18, 0xc1, 0xc0 | (group as u8) << 3, 4]);
        assert_eq!(inst.opcode(), *opcode);
    }
    let one = decode(&[0x62, 0xf4, 0xbc, 0x18, 0xd1, 0xd0]);
    assert_eq!(one.opcode(), Opcode::RCL_NDD);
    assert_eq!(one.operand(2), Operand::ImmediateU8 { imm: 1 });

    let shld = decode(&[0x62, 0xf4, 0xbc, 0x18, 0x24, 0xd8, 4]);
    assert_eq!(shld.opcode(), Opcode::SHLD_NDD);
    assert_eq!(shld.operand_count(), 4);
    assert_eq!(shld.operand(3), Operand::ImmediateU8 { imm: 4 });

    let shrd = decode(&[0x62, 0xf4, 0xbc, 0x18, 0xad, 0xd8]);
    assert_eq!(shrd.opcode(), Opcode::SHRD_NDD);
    assert_eq!(shrd.operand(3), Operand::Register { reg: RegSpec::cl() });

    assert_eq!(decode(&[0x62, 0xf4, 0xbc, 0x18, 0xf7, 0xd0]).opcode(), Opcode::NOT_NDD);
    assert_eq!(decode(&[0x62, 0xf4, 0xbc, 0x18, 0xf7, 0xd8]).opcode(), Opcode::NEG_NDD);
    assert_eq!(decode(&[0x62, 0xf4, 0xbc, 0x18, 0xff, 0xc0]).opcode(), Opcode::INC_NDD);
    assert_eq!(decode(&[0x62, 0xf4, 0xbc, 0x18, 0xff, 0xc8]).opcode(), Opcode::DEC_NDD);

    let imul_register = decode(&[0x62, 0xf4, 0xbc, 0x18, 0xaf, 0xc3]);
    assert_regs(&imul_register, &[RegSpec::r8(), RegSpec::rax(), RegSpec::rbx()]);
    let imul = decode(&[0x62, 0xf4, 0xbc, 0x18, 0x6b, 0xc0, 0x64]);
    assert_eq!(imul.opcode(), Opcode::IMUL_NDD);
    assert_eq!(imul.operand(2), Operand::ImmediateI8 { imm: 100 });
}

#[test]
fn grouped_immediates_and_width_variants() {
    let opcodes = [
        Opcode::ADD_NDD, Opcode::OR_NDD, Opcode::ADC_NDD, Opcode::SBB_NDD,
        Opcode::AND_NDD, Opcode::SUB_NDD, Opcode::XOR_NDD,
    ];
    for (group, opcode) in opcodes.iter().enumerate() {
        let inst = decode(&[0x62, 0xf4, 0xbc, 0x18, 0x83, 0xc0 | (group as u8) << 3, 1]);
        assert_eq!(inst.opcode(), *opcode);
        assert_eq!(inst.operand(2), Operand::ImmediateI8 { imm: 1 });
    }

    let word = decode(&[0x62, 0xf4, 0x3d, 0x18, 0xc1, 0xe0, 4]);
    let dword = decode(&[0x62, 0xf4, 0x3c, 0x18, 0xc1, 0xe0, 4]);
    let qword = decode(&[0x62, 0xf4, 0xbc, 0x18, 0xc1, 0xe0, 4]);
    assert_eq!(word.operand(0), Operand::Register { reg: RegSpec::r8w() });
    assert_eq!(dword.operand(0), Operand::Register { reg: RegSpec::r8d() });
    assert_eq!(qword.operand(0), Operand::Register { reg: RegSpec::r8() });

    let imul16 = decode(&[0x62, 0xf4, 0x3d, 0x18, 0x6b, 0xc0, 2]);
    assert_eq!(imul16.operand(0), Operand::Register { reg: RegSpec::r8w() });
    assert_eq!(decode(&[0x62, 0xf4, 0x3c, 0x18, 0xf6, 0xd0]).operand(0),
               Operand::Register { reg: RegSpec::r8b() });
}

#[test]
fn egpr_register_and_sib_address_extensions() {
    let registers = decode(&[0x62, 0x4c, 0x3c, 0x18, 0x29, 0xf8]);
    assert_regs(&registers, &[RegSpec::r8d(), RegSpec::r24d(), RegSpec::r31d()]);

    let memory = decode(&[0x62, 0xfc, 0xf8, 0x18, 0x03, 0x44, 0x91, 0x20]);
    assert_eq!(memory.operand(2), Operand::MemBaseIndexScaleDisp {
        base: RegSpec::r17(), index: RegSpec::r18(), scale: 4, disp: 0x20,
    });

    let base_five = decode(&[0x62, 0xfc, 0xfc, 0x18, 0x03, 0x04, 0x25]);
    assert_eq!(base_five.operand(2), Operand::MemDeref { base: RegSpec::r21() });

    let modrm_base_five = decode(&[0x62, 0xfc, 0xfc, 0x18, 0x03, 0x05]);
    assert_eq!(modrm_base_five.operand(2), Operand::MemDeref { base: RegSpec::r21() });
}

#[test]
fn map4_disp8_is_not_compressed() {
    let inst = decode(&[0x62, 0xf4, 0xec, 0x18, 0x2b, 0x4c, 0x24, 0x78]);
    assert_eq!(inst.operand(2), Operand::Disp { base: RegSpec::rsp(), disp: 0x78 });
}

#[test]
fn rejects_reserved_fields_and_disabled_or_non_long_mode_map4() {
    for bytes in [
        &[0x62, 0xf4, 0xbc, 0x19, 0x01, 0xd8][..],
        &[0x62, 0xf4, 0xbc, 0x98, 0x01, 0xd8][..],
        &[0x62, 0xf4, 0xbc, 0x38, 0x01, 0xd8][..],
        &[0x62, 0xf4, 0xbc, 0x08, 0x01, 0xd8][..],
        &[0x62, 0xf4, 0xbc, 0x18, 0x00, 0xc0][..],
        &[0x62, 0xf4, 0xbc, 0x18, 0xf7, 0xe0][..],
    ] {
        assert!(InstDecoder::minimal().with_apx().decode_slice(bytes).is_err());
    }

    let bytes = [0x62, 0xf4, 0xbc, 0x18, 0x01, 0xd8];
    assert!(InstDecoder::minimal().decode_slice(&bytes).is_err());
    assert!(yaxpeax_x86::protected_mode::InstDecoder::default().decode_slice(&bytes).is_err());
    assert!(yaxpeax_x86::real_mode::InstDecoder::default().decode_slice(&bytes).is_err());
}

#[test]
fn ordinary_evex_bits_are_not_apx_metadata() {
    let inst = InstDecoder::default()
        .decode_slice(&[0x62, 0xf1, 0x7c, 0x3d, 0x14, 0x0a])
        .expect("decode EVEX broadcast with k5 mask");

    assert!(!inst.nd());
    assert!(!inst.nf());
}

#[cfg(feature = "behavior")]
#[test]
fn nf_behavior_suppresses_writes_but_preserves_carry_reads() {
    use yaxpeax_x86::Access;

    let add_nf = decode(&[0x62, 0xf4, 0xfc, 0x0c, 0x01, 0xd8]);
    assert_eq!(add_nf.behavior().flags_access(), Some(Access::None));

    let adc_nf = decode(&[0x62, 0xf4, 0xfc, 0x0c, 0x11, 0xd8]);
    assert_eq!(adc_nf.behavior().flags_access(), Some(Access::Read));

    let promoted_imul = decode(&[0x62, 0xf4, 0xfc, 0x08, 0x6b, 0xc0, 0x64]);
    assert_eq!(promoted_imul.behavior().operand_access(0), Some(Access::Write));
}
