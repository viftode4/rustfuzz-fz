#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Ok(s)=std::str::from_utf8(d){ let _=humantime::parse_duration(s); let _=humantime::parse_rfc3339_weak(s); if let Ok(t)=humantime::parse_rfc3339(s){ let _=humantime::format_rfc3339(t).to_string(); } } });
