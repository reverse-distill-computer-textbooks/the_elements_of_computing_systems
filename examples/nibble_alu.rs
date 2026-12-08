//! Original four-bit educational ALU; not a Hack chip implementation.
fn nand(a:u8,b:u8)->u8 { 1 ^ (a & b) }
fn xor(a:u8,b:u8)->u8 {
    let t=nand(a,b);
    nand(nand(a,t),nand(b,t))
}
fn add_bit(a:u8,b:u8,c:u8)->(u8,u8) {
    let p=xor(a,b);
    (xor(p,c),nand(nand(a,b),nand(p,c)))
}
fn evaluate(a:u8,b:u8,sub:u8)->(u8,u8,u8) {
    let (mut word,mut carry)=(0,sub);
    let mut carry_in=0;
    for i in 0..4 {
        carry_in=carry;
        let (bit,next)=add_bit((a>>i)&1,xor((b>>i)&1,sub),carry);
        word|=bit<<i;
        carry=next;
    }
    (word,carry,carry_in^carry)
}
fn signed(n:u8)->i16 { if n<8 {n as i16} else {n as i16-16} }
fn main() {
    let mut cases=0;
    for a in 0..16 {
        for b in 0..16 {
            for sub in 0..=1 {
                let (out,carry,overflow)=evaluate(a,b,sub);
                let e=if sub==1 {a as i16-b as i16} else {a as i16+b as i16};
                assert_eq!(out as i16,e.rem_euclid(16));
                assert_eq!(carry,u8::from(if sub==1 {e>=0} else {e>=16}));
                let e_signed=if sub==1 {signed(a)-signed(b)} else {signed(a)+signed(b)};
                assert_eq!(overflow!=0,!(-8..=7).contains(&e_signed));
                cases+=1;
            }
        }
    }
    assert_eq!(cases,512);
    println!("Verified 512 nibble ALU cases: result, carry and signed overflow.");
}
