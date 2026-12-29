#![forbid(unsafe_code)]
#[derive(Clone, Copy, Debug)]
pub enum Op { Const(i32), Add, Return }
pub fn encode(ops: &[Op]) -> Result<Vec<u8>, &'static str> {
    let mut out = b"ATAB\0".to_vec();
    for op in ops {
        match op { Op::Const(n) => { out.push(1); out.extend(n.to_le_bytes()); }, Op::Add => out.push(2), Op::Return => out.push(255) }
        if out.len() > 65536 { return Err("size"); }
    }
    Ok(out)
}
#[cfg(test)] mod tests { use super::*; #[test] fn encoding() { assert_eq!(encode(&[Op::Const(42), Op::Return]).unwrap(), b"ATAB\0\x01\x2a\0\0\0\xff"); } }
