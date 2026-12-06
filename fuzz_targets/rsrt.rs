#![no_main]
use libfuzzer_sys::fuzz_target;
use reed_solomon_erasure::galois_8::ReedSolomon;
fuzz_target!(|d:&[u8]|{
 if d.len()<4 {return;}
 let k=(d[0]%12) as usize+1; let p=(d[1]%6) as usize+1; let len=(d[2]%70) as usize+1; let mask=d[3] as u16|((d.get(4).copied().unwrap_or(0) as u16)<<8);
 let body=&d[5.min(d.len())..];
 let rs=ReedSolomon::new(k,p).unwrap();
 let mut shards:Vec<Vec<u8>>=(0..k+p).map(|i| (0..len).map(|j| if i<k {*body.get((i*len+j)%body.len().max(1)).unwrap_or(&0)} else {0}).collect()).collect();
 rs.encode(&mut shards).unwrap();
 let orig=shards.clone();
 let mut opt:Vec<Option<Vec<u8>>>=shards.into_iter().map(Some).collect();
 let mut erased=0;
 for i in 0..k+p { if (mask>>(i%16))&1==1 && erased<p { opt[i]=None; erased+=1; } }
 rs.reconstruct(&mut opt).unwrap();
 for i in 0..k+p { assert_eq!(opt[i].as_ref().unwrap(),&orig[i],"shard {i} k={k} p={p} len={len}"); }
 assert!(rs.verify(&orig).unwrap());
});
