#![no_main]
use libfuzzer_sys::fuzz_target;
// WHATWG idempotence: reparsing a serialized URL must give the identical URL
fuzz_target!(|s:&str|{
 if let Ok(u)=url::Url::parse(s){
  let t=u.as_str();
  let v=url::Url::parse(t).expect("serialized URL fails to reparse");
  assert_eq!(u,v,"not idempotent: {s:?} -> {t:?}");
  assert_eq!(v.as_str(),t);
 }
});
