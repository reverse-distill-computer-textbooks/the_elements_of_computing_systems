//! Tiny stack evaluator for an original expression, not a course translator.
#[derive(Clone,Copy)]
enum Op { Push(i16), Add, Sub, Mul, Unknown }
use Op::*;

fn run(program:&[Op])->Result<u8,&'static str> {
    let mut stack:Vec<u8>=Vec::new();
    for &op in program {
        match op {
            Push(n)=>stack.push(n.rem_euclid(256) as u8),
            Unknown=>return Err("unknown operation"),
            Add|Sub|Mul=>{
                let r=stack.pop().ok_or("underflow")?;
                let l=stack.pop().ok_or("underflow")?;
                stack.push(match op {
                    Add=>l.wrapping_add(r),
                    Sub=>l.wrapping_sub(r),
                    Mul=>l.wrapping_mul(r),
                    _=>unreachable!(),
                });
            }
        }
    }
    if stack.len()!=1 { return Err("expected one result"); }
    Ok(stack[0])
}
fn main() {
    let v=[-128_i16,-1,0,1,127];
    let mut count=0;
    for a in v { for b in v { for c in v { for d in v {
        let expected=((a as i32-(b as i32+c as i32))*d as i32).rem_euclid(256) as u8;
        assert_eq!(run(&[Push(a),Push(b),Push(c),Add,Sub,Push(d),Mul]),Ok(expected));
        count+=1;
    }}}}
    assert_eq!(run(&[Push(4),Sub]),Err("underflow"));
    assert_eq!(run(&[Push(1),Push(2)]),Err("expected one result"));
    assert_eq!(run(&[Unknown]),Err("unknown operation"));
    assert_eq!(count,625);
    println!("Verified 625 stack runs and invalid-program handling.");
}
