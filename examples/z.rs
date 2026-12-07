use std::io::Read;
fn main(){
 let d=[0x28u8,0xb5,0x2f,0xfd,0,0x9a,0x5b,0,0,0];
 println!("zstd: {:?}", zstd::bulk::decompress(&d,1<<22).map(|v|v.len()));
 let mut o=Vec::new();
 match ruzstd::decoding::StreamingDecoder::new(&d[..]){Ok(mut s)=>{println!("ruzstd: {:?} len {}",s.read_to_end(&mut o).map(|_|()),o.len())},Err(e)=>println!("ruzstd new err {e}")}
}
