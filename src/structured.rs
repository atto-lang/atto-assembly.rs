//! Lossless structured wire codec. Validation precedes allocation on decode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub parameters: u8,
    pub locals: u8,
    pub instructions: Vec<Instruction>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instruction {
    Const(i32), Binary(u8), Get(u8), Set(u8), Call(u8),
    If, Else, End, Repeat(u8), Load, Store,
}
use Instruction::*;

pub fn encode(functions: &[Function]) -> Result<Vec<u8>, &'static str> {
    if !(1..=16).contains(&functions.len()) { return Err("count"); }
    let mut b = b"ATAB\x03".to_vec();
    b.push(functions.len() as u8);
    for f in functions {
        let slots = usize::from(f.parameters) + usize::from(f.locals);
        if slots > 16 { return Err("slots"); }
        b.extend([f.parameters, f.locals]);
        b.extend(std::iter::repeat(1).take(slots+1));
        b.push(0);
        for &op in &f.instructions {
            match op {
                Const(n) => { b.push(1); b.extend(n.to_le_bytes()); }
                Binary(n @ 2..=26) => b.push(n),
                Binary(_) => return Err("binary opcode"),
                Get(n) => b.extend([32,n]),
                Set(n) => b.extend([33,n]),
                Call(n) => b.extend([34,n]),
                If => b.push(35),
                Else => b.push(36),
                End => b.push(37),
                Repeat(n) => b.extend([38,n]),
                Load => b.push(48),
                Store => b.push(49),
            }
            if b.len() >= 65536 { return Err("size"); }
        }
        b.push(255);
    }
    atto_assembly_validator::validate(&b)?;
    Ok(b)
}

pub fn decode(bytes: &[u8]) -> Result<Vec<Function>, &'static str> {
    atto_assembly_validator::structured::plan(bytes)?;
    let mut src = bytes[5..].iter().copied();
    let mut next = || src.next().ok_or("truncated");
    let mut functions = Vec::new();
    for _ in 0..next()? {
        let parameters = next()?;
        let locals = next()?;
        for _ in 0..=usize::from(parameters)+usize::from(locals) {
            if next()? != 1 { return Err("type"); }
        }
        if next()? != 0 { return Err("effects"); }
        let mut instructions = Vec::new();
        loop {
            instructions.push(match next()? {
                1 => Const(i32::from_le_bytes([next()?,next()?,next()?,next()?])),
                n @ 2..=26 => Binary(n),
                32 => Get(next()?), 33 => Set(next()?), 34 => Call(next()?),
                35 => If, 36 => Else, 37 => End, 38 => Repeat(next()?),
                48 => Load, 49 => Store, 255 => break,
                _ => return Err("opcode"),
            });
        }
        functions.push(Function { parameters, locals, instructions });
    }
    if !src.as_slice().is_empty() { return Err("trailing"); }
    Ok(functions)
}

#[test]
fn preserve_structure() {
    let fs = [
        Function { parameters:1, locals:0, instructions:vec![Get(0),Const(2),Binary(4)] },
        Function { parameters:0, locals:1, instructions:vec![
            Const(1), If, Const(10),Set(0),Else,Const(-2),Set(0),End,
            Repeat(2),Const(0),Get(0),Store,End,Const(0),Load,Call(0)
        ] },
    ];
    let bytes = encode(&fs).unwrap();
    assert_eq!(decode(&bytes).unwrap(), fs);
    for end in 0..bytes.len() { assert!(decode(&bytes[..end]).is_err()); }
    let mut bad = fs;
    bad[0].instructions = vec![Binary(255)];
    assert!(encode(&bad).is_err());
}
