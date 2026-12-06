#![no_main]
use libfuzzer_sys::fuzz_target;
use bytes::*;
fuzz_target!(|d:&[u8]|{ if d.len()<3{return;} let mut b=BytesMut::from(&d[2..]); let n=d[0] as usize; let m=d[1] as usize; if n<=b.len(){ let a=b.split_to(n); let mut c=a.freeze(); if m<=c.len(){ let x=c.split_off(m); let _=x.slice(..x.len()/2); } } b.reserve(m*100); b.extend_from_slice(d); let mut f=b.freeze(); while f.len()>=2 { let _=f.get_u16(); } });
use bytes::Buf;
