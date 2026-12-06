#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Ok(v)=serde_yaml::from_slice::<serde_yaml::Value>(d){ if let Ok(s)=serde_yaml::to_string(&v){ let _=serde_yaml::from_str::<serde_yaml::Value>(&s).expect("reparse"); } } });
