use yaxpeax_x86::long_mode::{InstDecoder, Instruction, Opcode, Operand, RegSpec};

fn decode(bytes: &[u8]) -> Instruction {
    InstDecoder::minimal().with_avx512().decode_slice(bytes).unwrap()
}

fn assert_regs(inst: &Instruction, opcode: Opcode, regs: &[RegSpec]) {
    assert_eq!(inst.opcode(), opcode);
    assert_eq!(inst.operand_count() as usize, regs.len());
    for (i, reg) in regs.iter().enumerate() {
        assert_eq!(inst.operand(i as u8), Operand::Register { reg: *reg });
    }
}

#[test]
fn kmov_mask_register_widths() {
    for (bytes, opcode) in [
        (&[0xc5, 0xf9, 0x90, 0xca][..], Opcode::KMOVB),
        (&[0xc5, 0xf8, 0x90, 0xca][..], Opcode::KMOVW),
        (&[0xc4, 0xe1, 0xf9, 0x90, 0xca][..], Opcode::KMOVD),
        (&[0xc4, 0xe1, 0xf8, 0x90, 0xca][..], Opcode::KMOVQ),
    ] {
        assert_regs(
            &decode(bytes),
            opcode,
            &[RegSpec::mask(1), RegSpec::mask(2)],
        );
    }
}

#[test]
fn kmov_memory_directions_have_exact_widths() {
    for (load, store, opcode, width) in [
        (
            &[0xc5, 0xf9, 0x90, 0x08][..],
            &[0xc5, 0xf9, 0x91, 0x08][..],
            Opcode::KMOVB,
            1,
        ),
        (
            &[0xc5, 0xf8, 0x90, 0x08][..],
            &[0xc5, 0xf8, 0x91, 0x08][..],
            Opcode::KMOVW,
            2,
        ),
        (
            &[0xc4, 0xe1, 0xf9, 0x90, 0x08][..],
            &[0xc4, 0xe1, 0xf9, 0x91, 0x08][..],
            Opcode::KMOVD,
            4,
        ),
        (
            &[0xc4, 0xe1, 0xf8, 0x90, 0x08][..],
            &[0xc4, 0xe1, 0xf8, 0x91, 0x08][..],
            Opcode::KMOVQ,
            8,
        ),
    ] {
        let load = decode(load);
        assert_eq!(load.opcode(), opcode);
        assert_eq!(
            load.mem_size().and_then(|size| size.bytes_size()),
            Some(width)
        );
        assert_eq!(
            load.operand(0),
            Operand::Register {
                reg: RegSpec::mask(1)
            }
        );

        let store = decode(store);
        assert_eq!(store.opcode(), opcode);
        assert_eq!(
            store.mem_size().and_then(|size| size.bytes_size()),
            Some(width)
        );
        assert_eq!(
            store.operand(1),
            Operand::Register {
                reg: RegSpec::mask(1)
            }
        );
    }
}

#[test]
fn kmov_gpr_directions_and_widths() {
    for (to_mask, from_mask, opcode, gpr) in [
        (
            &[0xc5, 0xf9, 0x92, 0xc8][..],
            &[0xc5, 0xf9, 0x93, 0xc1][..],
            Opcode::KMOVB,
            RegSpec::eax(),
        ),
        (
            &[0xc5, 0xf8, 0x92, 0xc8][..],
            &[0xc5, 0xf8, 0x93, 0xc1][..],
            Opcode::KMOVW,
            RegSpec::eax(),
        ),
        (
            &[0xc4, 0xe1, 0x7b, 0x92, 0xc8][..],
            &[0xc4, 0xe1, 0x7b, 0x93, 0xc1][..],
            Opcode::KMOVD,
            RegSpec::eax(),
        ),
        (
            &[0xc4, 0xe1, 0xfb, 0x92, 0xc8][..],
            &[0xc4, 0xe1, 0xfb, 0x93, 0xc1][..],
            Opcode::KMOVQ,
            RegSpec::rax(),
        ),
    ] {
        assert_regs(&decode(to_mask), opcode, &[RegSpec::mask(1), gpr]);
        assert_regs(&decode(from_mask), opcode, &[gpr, RegSpec::mask(1)]);
    }
}

#[test]
fn mask_binary_families_decode_all_widths() {
    let families = [
        (
            0x41,
            [Opcode::KANDB, Opcode::KANDW, Opcode::KANDD, Opcode::KANDQ],
        ),
        (
            0x42,
            [
                Opcode::KANDNB,
                Opcode::KANDNW,
                Opcode::KANDND,
                Opcode::KANDNQ,
            ],
        ),
        (
            0x45,
            [Opcode::KORB, Opcode::KORW, Opcode::KORD, Opcode::KORQ],
        ),
        (
            0x46,
            [
                Opcode::KXNORB,
                Opcode::KXNORW,
                Opcode::KXNORD,
                Opcode::KXNORQ,
            ],
        ),
        (
            0x47,
            [Opcode::KXORB, Opcode::KXORW, Opcode::KXORD, Opcode::KXORQ],
        ),
        (
            0x4a,
            [Opcode::KADDB, Opcode::KADDW, Opcode::KADDD, Opcode::KADDQ],
        ),
    ];
    for (opcode_byte, opcodes) in families {
        let encodings = [
            [0xc5, 0xed, opcode_byte, 0xcb],
            [0xc5, 0xec, opcode_byte, 0xcb],
            [0xc4, 0xe1, 0xed, opcode_byte],
            [0xc4, 0xe1, 0xec, opcode_byte],
        ];
        assert_regs(
            &decode(&encodings[0]),
            opcodes[0],
            &[RegSpec::mask(1), RegSpec::mask(2), RegSpec::mask(3)],
        );
        assert_regs(
            &decode(&encodings[1]),
            opcodes[1],
            &[RegSpec::mask(1), RegSpec::mask(2), RegSpec::mask(3)],
        );
        let mut d = encodings[2].to_vec();
        d.push(0xcb);
        let mut q = encodings[3].to_vec();
        q.push(0xcb);
        assert_regs(
            &decode(&d),
            opcodes[2],
            &[RegSpec::mask(1), RegSpec::mask(2), RegSpec::mask(3)],
        );
        assert_regs(
            &decode(&q),
            opcodes[3],
            &[RegSpec::mask(1), RegSpec::mask(2), RegSpec::mask(3)],
        );
    }
}

#[test]
fn mask_unary_unpack_and_test_families_decode() {
    for (bytes, opcode) in [
        (&[0xc5, 0xf9, 0x44, 0xca][..], Opcode::KNOTB),
        (&[0xc5, 0xf8, 0x44, 0xca][..], Opcode::KNOTW),
        (&[0xc4, 0xe1, 0xf9, 0x44, 0xca][..], Opcode::KNOTD),
        (&[0xc4, 0xe1, 0xf8, 0x44, 0xca][..], Opcode::KNOTQ),
    ] {
        assert_regs(
            &decode(bytes),
            opcode,
            &[RegSpec::mask(1), RegSpec::mask(2)],
        );
    }

    for (bytes, opcode) in [
        (&[0xc5, 0xed, 0x4b, 0xcb][..], Opcode::KUNPCKBW),
        (&[0xc5, 0xec, 0x4b, 0xcb][..], Opcode::KUNPCKWD),
        (&[0xc4, 0xe1, 0xec, 0x4b, 0xcb][..], Opcode::KUNPCKDQ),
    ] {
        assert_regs(
            &decode(bytes),
            opcode,
            &[RegSpec::mask(1), RegSpec::mask(2), RegSpec::mask(3)],
        );
    }

    for opcode_byte in [0x98, 0x99] {
        let opcodes = if opcode_byte == 0x98 {
            [
                Opcode::KORTESTB,
                Opcode::KORTESTW,
                Opcode::KORTESTD,
                Opcode::KORTESTQ,
            ]
        } else {
            [
                Opcode::KTESTB,
                Opcode::KTESTW,
                Opcode::KTESTD,
                Opcode::KTESTQ,
            ]
        };
        for (bytes, opcode) in [
            (&[0xc5, 0xf9, opcode_byte, 0xca][..], opcodes[0]),
            (&[0xc5, 0xf8, opcode_byte, 0xca][..], opcodes[1]),
            (&[0xc4, 0xe1, 0xf9, opcode_byte, 0xca][..], opcodes[2]),
            (&[0xc4, 0xe1, 0xf8, opcode_byte, 0xca][..], opcodes[3]),
        ] {
            assert_regs(
                &decode(bytes),
                opcode,
                &[RegSpec::mask(1), RegSpec::mask(2)],
            );
        }
    }
}

#[test]
fn mask_shift_families_decode_immediates() {
    for (opcode_byte, opcodes) in [
        (0x30, [Opcode::KSHIFTRB, Opcode::KSHIFTRW]),
        (0x31, [Opcode::KSHIFTRD, Opcode::KSHIFTRQ]),
        (0x32, [Opcode::KSHIFTLB, Opcode::KSHIFTLW]),
        (0x33, [Opcode::KSHIFTLD, Opcode::KSHIFTLQ]),
    ] {
        for (w, opcode) in opcodes.iter().enumerate() {
            let vex = if w == 0 { 0x79 } else { 0xf9 };
            let inst = decode(&[0xc4, 0xe3, vex, opcode_byte, 0xca, 0x05]);
            assert_eq!(inst.opcode(), *opcode);
            assert_eq!(
                inst.operand(0),
                Operand::Register {
                    reg: RegSpec::mask(1)
                }
            );
            assert_eq!(
                inst.operand(1),
                Operand::Register {
                    reg: RegSpec::mask(2)
                }
            );
            assert_eq!(inst.operand(2), Operand::ImmediateU8 { imm: 5 });
        }
    }
}

#[test]
fn mask_encodings_reject_reserved_extensions_and_fields() {
    for bytes in [
        &[0xc4, 0x61, 0x78, 0x90, 0xc0][..],
        &[0xc4, 0xc1, 0x78, 0x90, 0xc0][..],
        &[0xc5, 0xe8, 0x90, 0xc0][..],
        &[0xc5, 0xfc, 0x44, 0xc0][..],
        &[0xc4, 0xe3, 0x7d, 0x30, 0xc0, 0x01][..],
    ] {
        assert!(
            InstDecoder::default().decode_slice(bytes).is_err(),
            "decoded {:02x?}",
            bytes
        );
    }
}

#[test]
fn mask_encodings_require_avx512() {
    let bytes = [0xc5, 0xf9, 0x90, 0xca];
    assert!(InstDecoder::minimal().decode_slice(&bytes).is_err());
    assert!(InstDecoder::minimal().with_avx512().decode_slice(&bytes).is_ok());
}

#[cfg(feature = "behavior")]
#[test]
fn mask_test_instructions_read_both_operands_and_write_flags() {
    use yaxpeax_x86::Access;

    for bytes in [
        &[0xc4, 0xe1, 0xf9, 0x98, 0xca][..],
        &[0xc4, 0xe1, 0xf8, 0x99, 0xca][..],
    ] {
        let inst = decode(bytes);
        let behavior = inst.behavior();
        assert_eq!(behavior.operand_access(0), Some(Access::Read));
        assert_eq!(behavior.operand_access(1), Some(Access::Read));
        assert_eq!(behavior.flags_access(), Some(Access::Write));
    }
}
