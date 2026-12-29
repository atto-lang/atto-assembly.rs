use super::Op;
/// Structural decoding plus v0 stack validation. Does not execute instructions.
pub fn decode(bytes: &[u8]) -> Result<Vec<Op>, &'static str> {
    if bytes.len() > 65536 || !bytes.starts_with(b"ATAB") || !matches!(bytes.get(4), Some(0 | 1)) { return Err("header or size"); }
    let mut pos = 5;
    let mut depth = 0usize;
    let mut ops = Vec::new();
    while pos < bytes.len() {
        let opcode = bytes[pos]; pos += 1;
        match opcode {
            1 => {
                let raw = bytes.get(pos..pos+4).ok_or("truncated constant")?;
                let n = i32::from_le_bytes(raw.try_into().map_err(|_| "constant")?);
                pos += 4; depth += 1;
                if depth > 256 { return Err("stack limit"); }
                ops.push(Op::Const(n));
            }
            2..=7 if opcode == 2 || bytes[4] == 1 => {
                if depth < 2 { return Err("underflow"); }
                depth -= 1; ops.push(match opcode { 2 => Op::Add, 3 => Op::Sub, 4 => Op::Mul, 5 => Op::And, 6 => Op::Or, 7 => Op::Xor, _ => return Err("opcode") });
            }
            255 => {
                if depth != 1 || pos != bytes.len() { return Err("invalid return"); }
                ops.push(Op::Return); return Ok(ops);
            }
            _ => return Err("unknown opcode"),
        }
    }
    Err("missing return")
}
