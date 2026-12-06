#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Ok(s)=std::str::from_utf8(d){ if let Ok(p)=glob::Pattern::new(s){ let _=p.matches("a/b/c.txt"); let _=p.matches(s); } } });
