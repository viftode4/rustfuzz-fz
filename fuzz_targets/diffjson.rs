#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{
 let a=serde_json::from_slice::<serde_json::Value>(d);
 let mut b=d.to_vec();
 let s=simd_json::serde::from_slice::<serde_json::Value>(&mut b);
 if a.is_ok()!=s.is_ok(){ panic!("accept mismatch serde_json={} simd_json={} {:?}",a.is_ok(),s.is_ok(),String::from_utf8_lossy(d)); }
 if let (Ok(x),Ok(y))=(a,s){ if x!=y { panic!("value mismatch {:?} vs {:?}",x,y); } }
});
