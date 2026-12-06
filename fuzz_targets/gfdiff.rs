#![no_main]
use libfuzzer_sys::fuzz_target;
use gf256::gf256;
fn mul(mut a:u16,mut b:u16)->u8{ let mut r:u16=0; while b!=0 { if b&1==1 {r^=a;} a<<=1; if a&0x100!=0 {a^=0x11d;} b>>=1; } r as u8 }
fuzz_target!(|d:&[u8]|{
 if d.len()<2 {return;}
 let (a,b)=(d[0],d[1]);
 assert_eq!((gf256(a)*gf256(b)).0, mul(a as u16,b as u16), "mul {a} {b}");
 if b!=0 { let q=(gf256(a)/gf256(b)).0; assert_eq!(mul(q as u16,b as u16),a,"div {a} {b}"); 
   let inv=gf256(b).checked_recip().expect("recip").0; assert_eq!(mul(inv as u16,b as u16),1,"inv {b}"); }
 else { assert!(gf256(b).checked_recip().is_none()); }
 assert_eq!((gf256(a)+gf256(b)).0,a^b);
});
