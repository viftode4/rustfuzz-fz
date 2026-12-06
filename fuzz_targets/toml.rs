#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Ok(s)=std::str::from_utf8(d){ if let Ok(v)=s.parse::<toml::Table>(){ let o=toml::to_string(&v); if let Ok(o)=o{ let _=o.parse::<toml::Table>().expect("reparse"); } } } });
