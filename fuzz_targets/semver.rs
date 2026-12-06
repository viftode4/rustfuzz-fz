#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|d:&[u8]|{ if let Ok(s)=std::str::from_utf8(d){ if let Ok(v)=semver::Version::parse(s){ let r=v.to_string(); assert_eq!(semver::Version::parse(&r).unwrap(),v);} let _=semver::VersionReq::parse(s); } });
