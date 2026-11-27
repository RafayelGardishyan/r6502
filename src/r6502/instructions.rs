#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    LDA, LDX, LDY,
    STA, STX, STY,
    TAX, TAY, TXA, TYA,
    TSX, TXS,
    PHA, PHP, PLA, PLP,
    AND, EOR, ORA,
    BIT,
    ADC, CMP, CPX, CPY,
    INC, INX, INY,
    DEC, DEX, DEY,
    ASL, LSR, ROR, ROL,
    NOP
}

pub const READ_ONLY: [Instruction; 10] = [Instruction::LDA, Instruction::LDX, Instruction::LDY, Instruction::AND, Instruction::ORA, Instruction::EOR, Instruction::ADC, Instruction::CMP, Instruction::CPX, Instruction::CPY];

pub const NOP: u8 = 0xEA;

// LDA
pub const LDA_IMM: u8 = 0xA9;
pub const LDA_ZP: u8  = 0xA5;
pub const LDA_ZPX: u8 = 0xB5;
pub const LDA_ABS: u8 = 0xAD;
pub const LDA_ABX: u8 = 0xBD;
pub const LDA_ABY: u8 = 0xB9;
pub const LDA_IDX: u8 = 0xA1;
pub const LDA_IDY: u8 = 0xB1;

// LDX
pub const LDX_IMM: u8 = 0xA2;
pub const LDX_ZP: u8 = 0xA6;
pub const LDX_ZPY: u8 = 0xB6;
pub const LDX_ABS: u8 = 0xAE;
pub const LDX_ABY: u8 = 0xBE;

// LDY
pub const LDY_IMM: u8 = 0xA0;
pub const LDY_ZP: u8 = 0xA4;
pub const LDY_ZPX: u8 = 0xB4;
pub const LDY_ABS: u8 = 0xAC;
pub const LDY_ABX: u8 = 0xBC;

// STA
pub const STA_ZP: u8 = 0x85;
pub const STA_ZPX: u8 = 0x95;
pub const STA_ABS: u8 = 0x8D;
pub const STA_ABX: u8 = 0x9D;
pub const STA_ABY: u8 = 0x99;
pub const STA_IDX: u8 = 0x81;
pub const STA_IDY: u8 = 0x91;

// STX
pub const STX_ZP: u8 = 0x86;
pub const STX_ZPY: u8 = 0x96;
pub const STX_ABS: u8 = 0x8E;

// STY
pub const STY_ZP: u8 = 0x84;
pub const STY_ZPX: u8 = 0x94;
pub const STY_ABS: u8 = 0x8C;

// Register Transfers (TAX TAY TXA TYA TSX TXS)
pub const TAX: u8 = 0xAA;
pub const TAY: u8 = 0xA8;
pub const TXA: u8 = 0x8A;
pub const TYA: u8 = 0x98;
pub const TSX: u8 = 0xBA;
pub const TXS: u8 = 0x9A;

// Stack Operations
pub const PHA: u8 = 0x48;
pub const PHP: u8 = 0x08;
pub const PLA: u8 = 0x68;
pub const PLP: u8 = 0x28;

// AND
pub const AND_IMM: u8 = 0x29;
pub const AND_ZP: u8 = 0x25;
pub const AND_ZPX: u8 = 0x35;
pub const AND_ABS: u8 = 0x2D;
pub const AND_ABX: u8 = 0x3D;
pub const AND_ABY: u8 = 0x39;
pub const AND_IDX: u8 = 0x21;
pub const AND_IDY: u8 = 0x31;

// EOR
pub const EOR_IMM: u8 = 0x49;
pub const EOR_ZP: u8 = 0x45;
pub const EOR_ZPX: u8 = 0x55;
pub const EOR_ABS: u8 = 0x4D;
pub const EOR_ABX: u8 = 0x5D;
pub const EOR_ABY: u8 = 0x59;
pub const EOR_IDX: u8 = 0x41;
pub const EOR_IDY: u8 = 0x51;

// OR
pub const ORA_IMM: u8 = 0x09;
pub const ORA_ZP: u8 = 0x05;
pub const ORA_ZPX: u8 = 0x15;
pub const ORA_ABS: u8 = 0x0D;
pub const ORA_ABX: u8 = 0x1D;
pub const ORA_ABY: u8 = 0x19;
pub const ORA_IDX: u8 = 0x01;
pub const ORA_IDY: u8 = 0x11;

// BIT
pub const BIT_ZP: u8 = 0x24;
pub const BIT_ABS: u8 = 0x2C;

// ADC
pub const ADC_IMM: u8 = 0x69;
pub const ADC_ZP: u8 = 0x65;
pub const ADC_ZPX: u8 = 0x75;
pub const ADC_ABS: u8 = 0x6D;
pub const ADC_ABX: u8 = 0x7D;
pub const ADC_ABY: u8 = 0x79;
pub const ADC_IDX: u8 = 0x61;
pub const ADC_IDY: u8 = 0x71;

// CMP
pub const CMP_IMM: u8 = 0xC9;
pub const CMP_ZP: u8 = 0xC5;
pub const CMP_ZPX: u8 = 0xD5;
pub const CMP_ABS: u8 = 0xCD;
pub const CMP_ABX: u8 = 0xDD;
pub const CMP_ABY: u8 = 0xD9;
pub const CMP_IDX: u8 = 0xC1;
pub const CMP_IDY: u8 = 0xD1;

// CPX
pub const CPX_IMM: u8 = 0xE0;
pub const CPX_ZP: u8 = 0xE4;
pub const CPX_ABS: u8 = 0xEC;

// CPY
pub const CPY_IMM: u8 = 0xC0;
pub const CPY_ZP: u8 = 0xC4;
pub const CPY_ABS: u8 = 0xCC;

// INC
pub const INC_ZP: u8 = 0xE6;
pub const INC_ZPX: u8 = 0xF6;
pub const INC_ABS: u8 = 0xEE;
pub const INC_ABX: u8 = 0xFE;

pub const INX: u8 = 0xE8;
pub const INY: u8 = 0xC8;

// DEC
pub const DEC_ZP: u8 = 0xC6;
pub const DEC_ZPX: u8 = 0xD6;
pub const DEC_ABS: u8 = 0xCE;
pub const DEC_ABX: u8 = 0xDE;

pub const DEX: u8 = 0xCA;
pub const DEY: u8 = 0x88;

// ASL
pub const ASL: u8 = 0x0A;
pub const ASL_ZP: u8 = 0x06;
pub const ASL_ZPX: u8 = 0x16;
pub const ASL_ABS: u8 = 0x0E;
pub const ASL_ABX: u8 = 0x1E;

// LSR
pub const LSR: u8 = 0x4A;
pub const LSR_ZP: u8 = 0x46;
pub const LSR_ZPX: u8 = 0x56;
pub const LSR_ABS: u8 = 0x4E;
pub const LSR_ABX: u8 = 0x5E;

// ROR
pub const ROR: u8 = 0x2A;
pub const ROR_ZP: u8 = 0x26;
pub const ROR_ZPX: u8 = 0x36;
pub const ROR_ABS: u8 = 0x2E;
pub const ROR_ABX: u8 = 0x3E;

// ROL
pub const ROL: u8 = 0x6A;
pub const ROL_ZP: u8 = 0x66;
pub const ROL_ZPX: u8 = 0x76;
pub const ROL_ABS: u8 = 0x6E;
pub const ROL_ABX: u8 = 0x7E;