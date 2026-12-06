#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Ok(s)=std::str::from_utf8(d){ if let Ok(t)=httpdate::parse_http_date(s){ let f=httpdate::fmt_http_date(t); let _=httpdate::parse_http_date(&f).unwrap(); } } });
