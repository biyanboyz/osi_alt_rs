pub const BITS : usize = usize::MIN.to_ne_bytes().len();
pub trait MemoryReader{ 
  fn read_into(&mut self, address: u64, buf: &mut [u8])->Result<(), (&'static str, u32, u32, String)>;
}
pub trait RegReader{ 
  fn read(&mut self, reg: u16)->Result<u64, (&'static str, u32, u32, String)>; 
}