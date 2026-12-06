#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Some(v)=shlex::split(std::str::from_utf8(d).unwrap_or("")){ let j=shlex::try_join(v.iter().map(|s|s.as_str())); if let Ok(j)=j{ assert_eq!(shlex::split(&j).unwrap(),v); } } });
