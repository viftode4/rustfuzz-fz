#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{
 let a=serde_json::from_slice::<serde_json::Value>(d);
 let mut b=d.to_vec();
 let s=simd_json::serde::from_slice::<serde_json::Value>(&mut b);
 if a.is_ok()!=s.is_ok(){ panic!("accept mismatch serde_json={} simd_json={} {:?}",a.is_ok(),s.is_ok(),String::from_utf8_lossy(d)); }
 if let (Ok(x),Ok(y))=(a,s){ if !eq(&x,&y) { panic!("value mismatch {:?} vs {:?}",x,y); } }
});

fn eq(a:&serde_json::Value,b:&serde_json::Value)->bool{
 use serde_json::Value::*;
 match(a,b){
  (Number(x),Number(y))=> x==y || (x.as_f64()==y.as_f64() && x.as_f64().is_some()),
  (Array(x),Array(y))=> x.len()==y.len() && x.iter().zip(y).all(|(p,q)|eq(p,q)),
  (Object(x),Object(y))=> x.len()==y.len() && x.iter().all(|(k,v)| y.get(k).map_or(false,|w|eq(v,w))),
  _=> a==b }
}
