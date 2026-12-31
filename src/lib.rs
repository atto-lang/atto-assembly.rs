#![forbid(unsafe_code)]
use Op::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Const(i32), Return,
    Add, Sub, Mul, And, Or, Xor, DivS, DivU, RemS, RemU, Shl, ShrS, ShrU, Rotl, Rotr, Eq, Ne, LtS, LtU, LeS, LeU, GtS, GtU, GeS, GeU
}
const BINARY: [Op; 25] = [
    Add, Sub, Mul, And, Or, Xor, DivS, DivU, RemS, RemU, Shl, ShrS, ShrU, Rotl, Rotr, Eq, Ne, LtS, LtU, LeS, LeU, GtS, GtU, GeS, GeU
];
pub mod decoder;
pub use decoder::decode;

pub fn encode(ops: &[Op]) -> Result<Vec<u8>, &'static str> {
    encode_version(0, ops)
}

pub fn encode_version(version: u8, ops: &[Op]) -> Result<Vec<u8>, &'static str> {
    if version > 2 { return Err("version"); }
    let mut out = b"ATAB".to_vec();
    out.push(version);
    for op in ops {
        match op {
            Const(n) => { out.push(1); out.extend(n.to_le_bytes()); }
            Return => out.push(255),
            _ => out.push(2 + BINARY.iter().position(|v| v == op).ok_or("opcode")? as u8),
        }
        if out.len() > 65536 { return Err("size"); }
    }
    decode(&out)?;
    Ok(out)
}

#[test]
fn wire_compatibility() {
    assert_eq!(encode(&[Const(42), Return]).unwrap(), b"ATAB\0\x01\x2a\0\0\0\xff");
    for (i, op) in BINARY.into_iter().enumerate() {
        let ops = [Const(i32::MIN), Const(-1), op, Return];
        for version in 0..=3 {
            let result = encode_version(version, &ops);
            if i >= [1,6,25,0][version as usize] {
                assert!(result.is_err());
            } else {
                let bytes = result.unwrap();
                assert_eq!(bytes[15], i as u8+2);
                assert_eq!(decode(&bytes).unwrap(), ops);
            }
        }
    }
    for bad in [&[Add, Return][..], &[Const(1)], &[Const(1), Return, Return]] {
        assert!(encode(bad).is_err());
    }
}

pub mod structured;
