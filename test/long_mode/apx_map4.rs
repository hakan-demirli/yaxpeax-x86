use yaxpeax_x86::long_mode::{ConditionCode, InstDecoder, Opcode, Operand, RegSpec};

fn decode(bytes: &[u8]) -> yaxpeax_x86::long_mode::Instruction {
    InstDecoder::minimal().with_apx().with_movbe().with_movrs().decode_slice(bytes)
        .unwrap_or_else(|err| panic!("failed to decode {:02x?}: {:?}", bytes, err))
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
    assert_eq!(inst.apx_cc(), 0);
    assert_eq!(inst.apx_dfv(), 0);
}

#[test]
fn movbe_register_widths_and_egprs() {
    let movbe = decode(&[0x62, 0xec, 0xfc, 0x08, 0x61, 0xc1]);
    assert_eq!(movbe.opcode(), Opcode::MOVBE);
    assert_regs(&movbe, &[RegSpec::r17(), RegSpec::r16()]);
    assert_regs(&decode(&[0x62, 0xec, 0x7c, 0x08, 0x61, 0xc1]),
                &[RegSpec::r17d(), RegSpec::r16d()]);
    assert_regs(&decode(&[0x62, 0xec, 0x7d, 0x08, 0x61, 0xc1]),
                &[RegSpec::r17w(), RegSpec::r16w()]);
    #[cfg(feature = "fmt")]
    assert_eq!(movbe.to_string(), "movbe r17, r16");
}

#[test]
fn movrs_memory_widths_destination_and_sib_egprs() {
    let qword = decode(&[0x62, 0xec, 0xf8, 0x08, 0x8b, 0x44, 0x91, 0x20]);
    assert_eq!(qword.opcode(), Opcode::MOVRS);
    assert_eq!(qword.operand(0), Operand::Register { reg: RegSpec::r16() });
    assert_eq!(qword.operand(1), Operand::MemBaseIndexScaleDisp {
        base: RegSpec::r17(), index: RegSpec::r18(), scale: 4, disp: 0x20,
    });
    assert_eq!(qword.mem_size().and_then(|size| size.bytes_size()), Some(8));
    #[cfg(feature = "fmt")]
    assert!(qword.to_string().starts_with("movrs r16, qword "));

    for (bytes, width) in [
        (&[0x62, 0xec, 0x78, 0x08, 0x8a, 0x00][..], 1),
        (&[0x62, 0xec, 0x79, 0x08, 0x8b, 0x00][..], 2),
        (&[0x62, 0xec, 0x78, 0x08, 0x8b, 0x00][..], 4),
    ] {
        let inst = decode(bytes);
        assert_eq!(inst.mem_size().and_then(|size| size.bytes_size()), Some(width));
        match inst.operand(0) {
            Operand::Register { reg } => assert_eq!(reg.width(), width),
            other => panic!("expected register, got {:?}", other),
        }
    }

    #[cfg(feature = "behavior")]
    {
        use yaxpeax_x86::Access;
        assert_eq!(qword.behavior().operand_access(0), Some(Access::Write));
        assert_eq!(qword.behavior().operand_access(1), Some(Access::Read));
    }
}

#[test]
fn map4_lea_address_size_and_egpr_sib() {
    let lea = decode(&[0x62, 0xec, 0xf8, 0x08, 0x8d, 0x44, 0x91, 0x20]);
    assert_eq!(lea.opcode(), Opcode::LEA);
    assert_eq!(lea.operand(0), Operand::Register { reg: RegSpec::r16() });
    assert_eq!(lea.operand(1), Operand::MemBaseIndexScaleDisp {
        base: RegSpec::r17(), index: RegSpec::r18(), scale: 4, disp: 0x20,
    });
    assert!(lea.mem_size().is_none());

    let addr32 = decode(&[0x67, 0x62, 0xec, 0x78, 0x08, 0x8d, 0x04, 0x91]);
    assert_eq!(addr32.operand(0), Operand::Register { reg: RegSpec::r16d() });
    assert_eq!(addr32.operand(1), Operand::MemBaseIndexScale {
        base: RegSpec::r17d(), index: RegSpec::r18d(), scale: 4,
    });
    let word = decode(&[0x62, 0xec, 0x79, 0x08, 0x8d, 0x00]);
    assert_eq!(word.operand(0), Operand::Register { reg: RegSpec::r16w() });

    #[cfg(feature = "behavior")]
    {
        use yaxpeax_x86::long_mode::behavior::AccessVisitor;

        struct LeaAccesses;
        impl AccessVisitor for LeaAccesses {
            fn register_read(&mut self, _reg: RegSpec) {}
            fn register_write(&mut self, _reg: RegSpec) {}
            fn get_register(&mut self, _reg: RegSpec) -> Option<u64> { None }
            fn memory_read(&mut self, _address: Option<u64>, _size: u32) {
                panic!("LEA must not report a memory read");
            }
            fn memory_write(&mut self, _address: Option<u64>, _size: u32) {
                panic!("LEA must not report a memory write");
            }
        }

        lea.behavior().visit_accesses(&mut LeaAccesses).unwrap();
    }
}

#[test]
fn data_ops_reject_invalid_shapes_reserved_fields_and_features() {
    for bytes in [
        &[0x62, 0xec, 0xfc, 0x08, 0x60, 0xc1][..],
        &[0x62, 0xec, 0xfc, 0x08, 0x60, 0x01][..],
        &[0x62, 0xec, 0xfc, 0x08, 0x61, 0x01][..],
        &[0x62, 0xec, 0xf8, 0x08, 0x8b, 0xc1][..],
        &[0x62, 0xec, 0xfc, 0x08, 0x8d, 0xc1][..],
        &[0x62, 0xec, 0xf9, 0x08, 0x8a, 0x00][..],
        &[0x62, 0xec, 0xf9, 0x08, 0x8b, 0x00][..],
        &[0x62, 0xec, 0xfd, 0x08, 0x60, 0xc1][..],
        &[0x62, 0xec, 0xfd, 0x08, 0x8d, 0x00][..],
        &[0x62, 0xec, 0xfc, 0x18, 0x8d, 0x00][..],
        &[0x62, 0xec, 0xfc, 0x0c, 0x60, 0xc1][..],
        &[0x62, 0xec, 0xf0, 0x08, 0x8b, 0x00][..],
        &[0x62, 0xec, 0xfc, 0x09, 0x8d, 0x00][..],
    ] {
        assert!(InstDecoder::minimal().with_apx().with_movbe().with_movrs()
            .decode_slice(bytes).is_err(), "decoded {:02x?}", bytes);
    }

    let movrs = [0x62, 0xec, 0xf8, 0x08, 0x8b, 0x00];
    let movbe = [0x62, 0xec, 0xfc, 0x08, 0x60, 0xc1];
    let lea = [0x62, 0xec, 0xfc, 0x08, 0x8d, 0x00];
    assert!(InstDecoder::minimal().with_movrs().decode_slice(&movrs).is_err());
    assert!(InstDecoder::minimal().with_apx().decode_slice(&movrs).is_err());
    assert!(InstDecoder::minimal().with_movbe().decode_slice(&movbe).is_err());
    assert!(InstDecoder::minimal().with_apx().decode_slice(&movbe).is_err());
    assert!(InstDecoder::minimal().decode_slice(&lea).is_err());
    for bytes in [&movrs[..], &movbe[..], &lea[..]] {
        assert!(yaxpeax_x86::protected_mode::InstDecoder::default().decode_slice(bytes).is_err());
        assert!(yaxpeax_x86::real_mode::InstDecoder::default().decode_slice(bytes).is_err());
    }
}

#[test]
fn cfcmov_conditions_nd_nf_and_widths() {
    let legacy = decode(&[0x62, 0xf4, 0xfc, 0x08, 0x44, 0xd8]);
    assert_eq!(legacy.opcode(), Opcode::CFCMOVZ);
    assert_eq!(legacy.apx_cc(), 4);
    assert!(legacy.opcode().is_cmovcc());
    assert_eq!(legacy.opcode().condition(), Some(ConditionCode::Z));
    assert_regs(&legacy, &[RegSpec::rbx(), RegSpec::rax()]);

    let reverse = decode(&[0x62, 0xf4, 0xfc, 0x0c, 0x42, 0xd8]);
    assert_eq!(reverse.opcode(), Opcode::CFCMOVB);
    assert!(reverse.nf());
    assert_regs(&reverse, &[RegSpec::rax(), RegSpec::rbx()]);

    let ndd = decode(&[0x62, 0xf4, 0xbc, 0x18, 0x4f, 0xc3]);
    assert_eq!(ndd.opcode(), Opcode::CFCMOVG);
    assert_eq!(ndd.apx_cc(), 15);
    assert_regs(&ndd, &[RegSpec::r8(), RegSpec::rax(), RegSpec::rbx()]);

    assert_regs(&decode(&[0x62, 0xf4, 0x7d, 0x08, 0x40, 0xc3]),
                &[RegSpec::ax(), RegSpec::bx()]);
    assert_regs(&decode(&[0x62, 0xf4, 0x7c, 0x08, 0x40, 0xc3]),
                &[RegSpec::eax(), RegSpec::ebx()]);

    let memory = decode(&[0x62, 0xfc, 0xf8, 0x18, 0x42, 0x44, 0x91, 0x20]);
    assert_eq!(memory.operand(2), Operand::MemBaseIndexScaleDisp {
        base: RegSpec::r17(), index: RegSpec::r18(), scale: 4, disp: 0x20,
    });
}

#[test]
fn setzu_is_byte_only_and_supports_egpr_memory() {
    let register = decode(&[0x62, 0xf4, 0x7f, 0x18, 0x45, 0xc3]);
    assert_eq!(register.opcode(), Opcode::SETZUNZ);
    assert_eq!(register.apx_cc(), 5);
    assert!(register.opcode().is_setcc());
    assert_eq!(register.opcode().condition(), Some(ConditionCode::NZ));
    assert_eq!(reg_num(register.operand(0)), 3);
    match register.operand(0) {
        Operand::Register { reg } => assert_eq!(reg.width(), 1),
        other => panic!("expected register, got {:?}", other),
    }
    #[cfg(feature = "fmt")]
    assert_eq!(register.to_string(), "setzunz bl");

    let memory = decode(&[0x62, 0xfc, 0x7f, 0x18, 0x40, 0x00]);
    assert_eq!(memory.opcode(), Opcode::SETZUO);
    assert_eq!(memory.operand(0), Operand::MemDeref { base: RegSpec::r16() });
    assert_eq!(memory.mem_size().and_then(|size| size.bytes_size()), Some(1));
}

#[test]
fn ccmp_register_immediate_conditions_and_dfv() {
    let register = decode(&[0x62, 0xf4, 0x9c, 0x00, 0x39, 0xd8]);
    assert_eq!(register.opcode(), Opcode::CCMPO);
    assert_eq!(register.apx_cc(), 0);
    assert_eq!(register.apx_dfv(), 0b0011);
    assert_regs(&register, &[RegSpec::rax(), RegSpec::rbx()]);

    let reverse = decode(&[0x62, 0xf4, 0x9c, 0x08, 0x3b, 0xd8]);
    assert_eq!(reverse.opcode(), Opcode::CCMPS);
    assert_eq!(reverse.apx_cc(), 8);
    assert_eq!(reverse.opcode().condition(), Some(ConditionCode::S));
    assert_regs(&reverse, &[RegSpec::rbx(), RegSpec::rax()]);

    let immediate = decode(&[0x62, 0xf4, 0x9c, 0x01, 0x83, 0xf8, 0xfb]);
    assert_eq!(immediate.opcode(), Opcode::CCMPNO);
    assert_eq!(immediate.apx_dfv(), 0b0011);
    assert_eq!(immediate.operand(0), Operand::Register { reg: RegSpec::rax() });
    assert_eq!(immediate.operand(1), Operand::ImmediateI8 { imm: -5 });

    let byte = decode(&[0x62, 0xf4, 0x1c, 0x02, 0x38, 0xc3]);
    assert_eq!(byte.opcode(), Opcode::CCMPB);
    assert_eq!(byte.apx_dfv(), 0b0011);
    assert_eq!(reg_num(byte.operand(0)), 3);
    assert_eq!(reg_num(byte.operand(1)), 0);

    let memory = decode(&[0x62, 0x6c, 0xe0, 0x00, 0x39, 0x44, 0x91, 0x20]);
    assert_eq!(memory.operand(0), Operand::MemBaseIndexScaleDisp {
        base: RegSpec::r17(), index: RegSpec::r18(), scale: 4, disp: 0x20,
    });
    assert_eq!(memory.operand(1), Operand::Register { reg: RegSpec::r24() });
}

#[test]
fn ccmp_byte_ignores_w() {
    for w in [0x1c, 0x9c] {
        let inst = decode(&[0x62, 0xf4, w, 0x00, 0x38, 0xc3]);
        assert_eq!(inst.opcode(), Opcode::CCMPO);
        assert_eq!(reg_num(inst.operand(0)), 3);
        assert_eq!(reg_num(inst.operand(1)), 0);
        match inst.operand(0) {
            Operand::Register { reg } => assert_eq!(reg.width(), 1),
            other => panic!("expected register, got {:?}", other),
        }
    }
}

#[test]
fn ctest_widths_dfv_and_egpr_addressing() {
    let qword = decode(&[0x62, 0xf4, 0xe4, 0x00, 0x85, 0xd8]);
    assert_eq!(qword.opcode(), Opcode::CTESTO);
    assert_eq!(qword.apx_dfv(), 0b1100);
    assert_regs(&qword, &[RegSpec::rax(), RegSpec::rbx()]);

    let word = decode(&[0x62, 0xf4, 0x65, 0x0f, 0x85, 0xd8]);
    assert_eq!(word.opcode(), Opcode::CTESTG);
    assert_regs(&word, &[RegSpec::ax(), RegSpec::bx()]);

    let memory = decode(&[0x62, 0x6c, 0xe0, 0x00, 0x85, 0x44, 0x91, 0x20]);
    assert_eq!(memory.operand(0), Operand::MemBaseIndexScaleDisp {
        base: RegSpec::r17(), index: RegSpec::r18(), scale: 4, disp: 0x20,
    });
    assert_eq!(memory.operand(1), Operand::Register { reg: RegSpec::r24() });
}

#[test]
fn stack_pairs_decode_display_and_extend_both_registers() {
    let cases = [
        (&[0x62, 0xf4, 0x64, 0x18, 0xff, 0xf0][..], Opcode::PUSH2, "push2 rax, rbx"),
        (&[0x62, 0xf4, 0x64, 0x18, 0x8f, 0xc0][..], Opcode::POP2, "pop2 rax, rbx"),
        (&[0x62, 0xf4, 0xe4, 0x18, 0xff, 0xf0][..], Opcode::PUSH2P, "push2p rax, rbx"),
        (&[0x62, 0xf4, 0xe4, 0x18, 0x8f, 0xc0][..], Opcode::POP2P, "pop2p rax, rbx"),
    ];
    for (bytes, opcode, display) in cases {
        let inst = decode(bytes);
        assert_eq!(inst.opcode(), opcode);
        assert_regs(&inst, &[RegSpec::rax(), RegSpec::rbx()]);
        #[cfg(feature = "fmt")]
        assert_eq!(inst.to_string(), display);
        #[cfg(not(feature = "fmt"))]
        let _ = display;
    }

    let egpr = decode(&[0x62, 0xfc, 0x64, 0x10, 0xff, 0xf0]);
    assert_eq!(egpr.opcode(), Opcode::PUSH2);
    assert_regs(&egpr, &[RegSpec::r16(), RegSpec::r19()]);
}

#[test]
fn stack_pairs_reject_reserved_and_illegal_encodings() {
    for bytes in [
        &[0x62, 0xf4, 0x64, 0x18, 0xff, 0x30][..],
        &[0x62, 0xf4, 0x64, 0x18, 0x8f, 0xc8][..],
        &[0x62, 0xf4, 0x64, 0x18, 0xff, 0xf4][..],
        &[0x62, 0xf4, 0x5c, 0x18, 0xff, 0xf0][..],
        &[0x62, 0xf4, 0x7c, 0x18, 0x8f, 0xc0][..],
        &[0x62, 0xf4, 0x64, 0x08, 0xff, 0xf0][..],
        &[0x62, 0xf4, 0x64, 0x1c, 0xff, 0xf0][..],
        &[0x62, 0xf4, 0x64, 0x38, 0xff, 0xf0][..],
        &[0x62, 0xf4, 0x64, 0x98, 0xff, 0xf0][..],
        &[0x62, 0xf4, 0x65, 0x18, 0xff, 0xf0][..],
        &[0x62, 0xf3, 0x64, 0x18, 0xff, 0xf0][..],
    ] {
        assert!(InstDecoder::minimal().with_apx().decode_slice(bytes).is_err(), "{:02x?}", bytes);
    }
}

#[test]
fn stack_pairs_require_apx_in_long_mode() {
    let bytes = [0x62, 0xf4, 0x64, 0x18, 0xff, 0xf0];
    assert!(InstDecoder::minimal().decode_slice(&bytes).is_err());
    assert!(yaxpeax_x86::protected_mode::InstDecoder::default().decode_slice(&bytes).is_err());
    assert!(yaxpeax_x86::real_mode::InstDecoder::default().decode_slice(&bytes).is_err());
}

#[cfg(feature = "behavior")]
#[test]
fn stack_pair_behavior_reports_registers_and_two_qwords() {
    use yaxpeax_x86::long_mode::behavior::AccessVisitor;
    use yaxpeax_x86::Access;

    #[derive(Default)]
    struct Accesses {
        reads: Vec<RegSpec>,
        writes: Vec<RegSpec>,
        memory_reads: Vec<(Option<u64>, u32)>,
        memory_writes: Vec<(Option<u64>, u32)>,
    }

    impl AccessVisitor for Accesses {
        fn register_read(&mut self, reg: RegSpec) { self.reads.push(reg); }
        fn register_write(&mut self, reg: RegSpec) { self.writes.push(reg); }
        fn get_register(&mut self, reg: RegSpec) -> Option<u64> {
            self.register_read(reg);
            if reg == RegSpec::rsp() { Some(0x1000) } else { None }
        }
        fn memory_read(&mut self, address: Option<u64>, size: u32) {
            self.memory_reads.push((address, size));
        }
        fn memory_write(&mut self, address: Option<u64>, size: u32) {
            self.memory_writes.push((address, size));
        }
    }

    let push = decode(&[0x62, 0xf4, 0x64, 0x18, 0xff, 0xf0]);
    assert_eq!(push.behavior().operand_access(0), Some(Access::Read));
    assert_eq!(push.behavior().operand_access(1), Some(Access::Read));
    let mut accesses = Accesses::default();
    push.behavior().visit_accesses(&mut accesses).unwrap();
    assert_eq!(accesses.memory_writes, vec![(Some(0xff8), 8), (Some(0xff0), 8)]);
    assert!(accesses.reads.contains(&RegSpec::rax()));
    assert!(accesses.reads.contains(&RegSpec::rbx()));
    assert!(accesses.reads.contains(&RegSpec::rsp()));
    assert!(accesses.writes.contains(&RegSpec::rsp()));

    let pop = decode(&[0x62, 0xf4, 0x64, 0x18, 0x8f, 0xc0]);
    assert_eq!(pop.behavior().operand_access(0), Some(Access::Write));
    assert_eq!(pop.behavior().operand_access(1), Some(Access::Write));
    let mut accesses = Accesses::default();
    pop.behavior().visit_accesses(&mut accesses).unwrap();
    assert_eq!(accesses.memory_reads, vec![(Some(0x1000), 8), (Some(0x1008), 8)]);
    assert!(accesses.writes.contains(&RegSpec::rax()));
    assert!(accesses.writes.contains(&RegSpec::rbx()));
    assert!(accesses.writes.contains(&RegSpec::rsp()));
}

#[test]
fn conditional_reserved_fields_and_mode_gates() {
    for bytes in [
        &[0x62, 0xf4, 0xfc, 0x09, 0x40, 0xc0][..],
        &[0x62, 0xf4, 0xfc, 0x88, 0x40, 0xc0][..],
        &[0x62, 0xf4, 0xfc, 0x28, 0x40, 0xc0][..],
        &[0x62, 0xf4, 0x7f, 0x1c, 0x40, 0xc0][..],
        &[0x62, 0xf4, 0x7f, 0x08, 0x40, 0xc0][..],
        &[0x62, 0xf4, 0xff, 0x18, 0x40, 0xc0][..],
        &[0x62, 0xf4, 0x9c, 0x80, 0x39, 0xc0][..],
        &[0x62, 0xf4, 0x9c, 0x20, 0x39, 0xc0][..],
        &[0x62, 0xf4, 0x9c, 0x10, 0x83, 0xf8, 0x01][..],
    ] {
        assert!(InstDecoder::minimal().with_apx().decode_slice(bytes).is_err(), "{:02x?}", bytes);
    }

    let families = [
        &[0x62, 0xf4, 0xfc, 0x08, 0x40, 0xc0][..],
        &[0x62, 0xf4, 0x7f, 0x18, 0x40, 0xc0][..],
        &[0x62, 0xf4, 0x9c, 0x00, 0x39, 0xc0][..],
        &[0x62, 0xf4, 0xe4, 0x00, 0x85, 0xc0][..],
    ];
    for bytes in families {
        assert!(InstDecoder::minimal().decode_slice(bytes).is_err());
        assert!(yaxpeax_x86::protected_mode::InstDecoder::default().decode_slice(bytes).is_err());
        assert!(yaxpeax_x86::real_mode::InstDecoder::default().decode_slice(bytes).is_err());
    }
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

    let cfcmov = decode(&[0x62, 0xf4, 0xbc, 0x18, 0x42, 0xc3]);
    assert_eq!(cfcmov.behavior().flags_access(), Some(Access::Read));
    assert_eq!(cfcmov.behavior().operand_access(2), Some(Access::Read));

    let setzu = decode(&[0x62, 0xf4, 0x7f, 0x18, 0x40, 0xc0]);
    assert_eq!(setzu.behavior().flags_access(), Some(Access::Read));
    assert_eq!(setzu.behavior().operand_access(0), Some(Access::Write));

    let ccmp = decode(&[0x62, 0xf4, 0x9c, 0x00, 0x39, 0xd8]);
    assert_eq!(ccmp.behavior().flags_access(), Some(Access::ReadWrite));
    assert_eq!(ccmp.behavior().operand_access(0), Some(Access::Read));

    let ctest = decode(&[0x62, 0xf4, 0xe4, 0x00, 0x85, 0xc0]);
    assert_eq!(ctest.behavior().flags_access(), Some(Access::ReadWrite));
}
