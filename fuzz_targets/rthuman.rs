#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Ok(s)=std::str::from_utf8(d){
 if let Ok(dur)=humantime::parse_duration(s){ let f=humantime::format_duration(dur).to_string(); let back=humantime::parse_duration(&f).expect("fmt not reparsable"); assert_eq!(dur,back,"dur roundtrip {s:?} {f:?}"); }
 if let Ok(t)=humantime::parse_rfc3339_weak(s){ let f=humantime::format_rfc3339_nanos(t).to_string(); let back=humantime::parse_rfc3339(&f).expect("rfc fmt not reparsable"); assert_eq!(t,back,"rfc roundtrip {s:?} {f:?}"); }
}});
