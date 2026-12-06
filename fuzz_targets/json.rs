#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Ok(v)=serde_json::from_slice::<serde_json::Value>(d){ let s=serde_json::to_string(&v).unwrap(); let _=serde_json::from_str::<serde_json::Value>(&s).expect("reparse"); } });
