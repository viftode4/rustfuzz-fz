#![no_main]
use libfuzzer_sys::fuzz_target;
use std::io::Read;
// differential: ruzstd (pure Rust) vs libzstd (C) decoding the same bytes
fuzz_target!(|d:&[u8]|{
 if d.is_empty(){return;} let cap:usize=1<<22;
 let c=zstd::bulk::decompress(d,cap).ok();
 let mut out=Vec::new();
 let r=match ruzstd::decoding::StreamingDecoder::new(d){
  Ok(dec)=>{ let mut t=dec.take(cap as u64+1); t.read_to_end(&mut out).map(|_|()).ok() }
  Err(_)=>None };
 match (c,r){
  (Some(a),Some(())) => { if a.len()<cap && out.len()<=cap { assert_eq!(a,out,"output differs"); } }
  (Some(a),None) => { if a.len()<cap {panic!("libzstd ok ({} B) but ruzstd rejects",a.len());} }
  _ => {}
 }
});
