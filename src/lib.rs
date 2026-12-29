#![forbid(unsafe_code)]
#[derive(Clone, Copy, Debug)]
pub enum Op { Const(i32), Add, Sub, Mul, And, Or, Xor, Return }
pub fn encode(ops: &[Op]) -> Result<Vec<u8>, &'static str> {
    encode_version(0, ops)
}
pub fn encode_version(version: u8, ops: &[Op]) -> Result<Vec<u8>, &'static str> {
    if version > 1 { return Err("version"); }
    let mut out = b"ATAB".to_vec(); out.push(version);
    for op in ops {
        match op { Op::Const(n) => { out.push(1); out.extend(n.to_le_bytes()); }, Op::Add => out.push(2), Op::Sub if version == 1 => out.push(3), Op::Mul if version == 1 => out.push(4), Op::And if version == 1 => out.push(5), Op::Or if version == 1 => out.push(6), Op::Xor if version == 1 => out.push(7), Op::Return => out.push(255), _ => return Err("opcode/version") }
        if out.len() > 65536 { return Err("size"); }
    }
    Ok(out)
}
#[cfg(test)] mod tests { use super::*; #[test] fn encoding() { assert_eq!(encode(&[Op::Const(42), Op::Return]).unwrap(), b"ATAB\0\x01\x2a\0\0\0\xff"); } }

pub mod decoder;
pub use decoder::decode;
#[cfg(test)] mod roundtrip { use super::*; #[test] fn valid() { let b=encode(&[Op::Const(40),Op::Const(2),Op::Add,Op::Return]).unwrap(); assert_eq!(decode(&b).unwrap().len(),4); } #[test] fn invalid() { assert!(decode(b"ATAB\0\x02\xff").is_err()); } }
