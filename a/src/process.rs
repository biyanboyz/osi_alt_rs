use crate::kernelinfo;

pub fn taskd<T: crate::machine::MemoryReader>(kernelinfo: &crate::kernelinfo::Data<u64>, machine: &mut T)->Result<u64, (&'static str, u32, u32, String)>{
  {
    let mut buf = [0u8;8];
    crate::machine::MemoryReader::read_into(machine, kernelinfo.task.per_cpu_offsets_addr, &mut buf).map_err(|_| (file!(), line!(), column!(), String::new())).map(|_| buf).map(|v| u64::from_le_bytes(v))
  }.and_then(|v|{
    let mut buf = [0u8;8];
    crate::machine::MemoryReader::read_into(machine, v + kernelinfo.task.current_task_addr, &mut buf).map_err(|_| (file!(), line!(), column!(), String::new())).map(|_| buf).map(|v| u64::from_le_bytes(v))
  })
}
pub fn process<T: crate::machine::MemoryReader>(kernelinfo: &crate::kernelinfo::Data<u64>, machine: &mut T, taskd: u64)->Result<fbs::Process, (&'static str, u32, u32, String)>{
  let pid = {
    let mut buf = [0u8;4];
    crate::machine::MemoryReader::read_into(machine, taskd + kernelinfo.task.tgid_offset, &mut buf).map_err(|_| (file!(), line!(), column!(), String::new())).map(|_| buf).map(|v| i32::from_le_bytes(v))
  };
  let ppid = {
    let mut buf = [0u8;4];
    crate::machine::MemoryReader::read_into(machine, taskd + kernelinfo.task.real_parent_offset, &mut buf).map_err(|_| (file!(), line!(), column!(), String::new())).map(|_| buf).map(|v| i32::from_le_bytes(v))
  };
  let ctime = {
    let mut buf = [0u8;8];
    crate::machine::MemoryReader::read_into(machine, taskd + kernelinfo.task.start_time_offset, &mut buf).map_err(|_| (file!(), line!(), column!(), String::new())).map(|_| buf).map(|v| u64::from_le_bytes(v))
  };
  let name = {
    let mut buf = vec![0u8;<usize as std::convert::TryFrom::<_>>::try_from(kernelinfo.task.comm_size).unwrap()];
    crate::machine::MemoryReader::read_into(machine, taskd + kernelinfo.task.comm_offset, &mut buf).map_err(|_| (file!(), line!(), column!(), String::new())).map(|_| buf).and_then(|v| String::from_utf8(v).map_err(|v| (file!(), line!(), column!(), format!("{:?}", v))))
  };
  match (pid, ppid, ctime, name){
    (Ok(pid), Ok(ppid), Ok(ctime), Ok(name)) => Ok(fbs::Process{
      taskd_one: Vec::from([taskd]),
      pid_one: Vec::from([pid]),
      ppid_one: Vec::from([ppid]),
      ctime_one: Vec::from([ctime]),
      name_maybe_one: Vec::from([name]),
    }),
    (pid, ppid, ctime, name) => Err((
      file!(), line!(), column!(), format!("{:?}", (pid, ppid, ctime, name))
    ))
  }
}
pub fn string(x: &str)->String{
  x.chars().take_while(|v| (v)!=&'\0' && v!=&'\\' && v!=&'/').collect::<String>()
}
pub type IsHeap = bool;
#[derive(Debug)] pub struct ModmapIter<
  'a, 
  Memory: super::machine::MemoryReader,
  MapperFn: FnMut (&mut Memory, fbs::ComRecvTypeModmapTypeData)->Option<Mapper>,
  Mapper,
>{
  pub memory: &'a mut Memory,
  pub mapper: &'a mut MapperFn,
  pub kernelinfo: &'a super::kernelinfo::Data::<u64>,
  pub vma_first: Option<u64>,
  pub vma: u64,
}
impl<
  'a, 
  Memory: super::machine::MemoryReader,
  MapperFn: FnMut (&mut Memory, fbs::ComRecvTypeModmapTypeData)->Option<Mapper>,
  Mapper,
> ModmapIter<'a, Memory, MapperFn, Mapper>{
  pub fn convert((memory, kernelinfo, mapper, taskd): (&'a mut Memory, &'a kernelinfo::Data<u64>, &'a mut MapperFn, u64)) -> Result<Self, ()> {
    taskd.checked_add(kernelinfo.task.mm_offset)
    .and_then(|v|{
      let mut buf = [0u8;8];
      if super::machine::MemoryReader::read_into(memory, v, &mut buf).is_ok(){
        let buf = u64::from_le_bytes(buf);
        Some((memory, buf))
      } else { None }
    })
    .and_then(|(mem, v)| v.checked_add(kernelinfo.mm.mmap_offset).map(|v| (mem, v)))
    .and_then(|(mem, v)|{
      let mut buf = [0u8;8];
      if super::machine::MemoryReader::read_into(mem, v, &mut buf).is_ok(){
        let buf = u64::from_le_bytes(buf);
        Some((mem, buf))
      } else { None }
    })
    .map(|(memory, vma)|{
      Self{ memory, mapper, kernelinfo, vma_first: None, vma, }
    })
    .ok_or(())
  }
}
impl<
  'a, 
  Memory: super::machine::MemoryReader,
  MapperFn: FnMut(&mut Memory, fbs::ComRecvTypeModmapTypeData)->Option<Mapper>,
  Mapper,
> Iterator for ModmapIter<'a, Memory, MapperFn, Mapper>{
  type Item = Option<Mapper>;
  fn next(&mut self) -> Option<Self::Item> {
    fn read_to_u64<Memory: super::machine::MemoryReader>(memory: &mut Memory, address: u64)->Result<u64, (&'static str, u32, u32, String)>{
      let mut ret = [0u8;8];
      match memory.read_into(address, &mut ret){
        Ok(())=>Ok(u64::from_le_bytes(ret)),
        Err(e)=>Err(e),
      }
    }
    let ret = {
      if let Ok((vma_start, vma_end)) = {
        (self.vma != 0 && self.vma_first.as_ref() != Some(&self.vma))
        .then(||{}).ok_or((file!(), line!(), column!(), String::new()))
        .and_then(|()| {
          match (
            read_to_u64(self.memory, self.vma + self.kernelinfo.vma.vm_start_offset),
            read_to_u64(self.memory, self.vma + self.kernelinfo.vma.vm_end_offset),
          ){
            (Ok(vma_start), Ok(vma_end))=>Ok((vma_start, vma_end)),
            (vma_start, vma_end)=>Err((file!(), line!(), column!(), format!("{:?}", [vma_start, vma_end]))),
          }
        })
      }{
        if let Some(vma_dentry) = {
          (read_to_u64(self.memory, (self.vma + self.kernelinfo.vma.vm_file_offset))).ok()
          .filter(|v| *v != 0)
          .and_then(|v| v.checked_add(self.kernelinfo.fs.f_path_dentry_offset))
          .and_then(|v| read_to_u64(self.memory, v).ok())
          .inspect(|v|{ (v); })
        }{ 
          let name = {
            let mut parent = vma_dentry;
            let mut vma_dentry = 0;
            let mut pcomps = Vec::new();
            loop{ ();
              if let Some(name) = (
                (parent != vma_dentry).then(||{
                  vma_dentry = parent; ()
                })
                .and_then(|()| read_to_u64(self.memory, vma_dentry + self.kernelinfo.path.d_parent_offset).ok())
                .inspect(|v|{ (v); })
                .and_then(|new_parent|{
                  parent = new_parent;
                  let d_name = <usize as std::convert::TryFrom::<_>>::try_from(self.kernelinfo.qstr.size).unwrap();
                  let mut d_name = vec![0u8;d_name];
                  if super::machine::MemoryReader::read_into(self.memory, vma_dentry + self.kernelinfo.path.d_name_offset, &mut d_name).is_ok(){
                    Some(d_name)
                  } else { None }
                })
                .and_then(|d_name|{
                  let guest_addr = (d_name.get(8..16).ok_or((file!(), line!(), column!(), String::new())).map(|v|{
                    let mut buf = [0u8;8] ; buf.copy_from_slice(v); buf
                  }).map(|v| u64::from_le_bytes(v)));
                  let pcomp_length = (d_name.get(4..8).ok_or((file!(), line!(), column!(), String::new())).map(|v|{
                    let mut buf = [0u8;4] ; buf.copy_from_slice(v); buf
                  }).map(|v| u32::from_le_bytes(v)).and_then(|v| <u64 as std::convert::TryFrom::<_>>::try_from(v).map_err(|v| (file!(), line!(), column!(), format!("{:?}", v)))).map(|v| v + 1 + 1)
                  .and_then(|v| <usize as std::convert::TryFrom::<_>>::try_from(v).map_err(|v| (file!(), line!(), column!(), format!("{:?}", v)))));
                  if let (Ok(guest_addr), Ok(pcomp_length)) = (guest_addr, pcomp_length){ Some((guest_addr, pcomp_length)) }
                  else { None }
                })
                .inspect(|v|{ (v); })
                .and_then(|(guest_addr, pcomp_length)|{
                  let mut buf = vec![0u8;pcomp_length];
                  super::machine::MemoryReader::read_into(self.memory, guest_addr, &mut buf).ok()
                  .and_then(|()| 
                    if buf.iter().nth(0).and_then(|v| char::from_u32(<u32 as std::convert::From::<_>>::from(*v))).map(|v| v.is_alphanumeric()) == Some(true){
                      String::from_utf8(buf).ok() 
                    }
                    else { None }
                  )
                })
              ){ pcomps.push(name); } else { break; }
            };
            if !pcomps.is_empty(){ pcomps.reverse(); Some(pcomps) } else { None }
          };
          Some((self.mapper)(self.memory, fbs::ComRecvTypeModmapTypeData{
            kind_one: Vec::from([fbs::ComRecvTypeModmapKind{ value_one: Vec::from([
              fbs::ComRecvTypeModmapKindValue::ComRecvTypeModmapKindFile(Box::new(fbs::ComRecvTypeModmapKindFile{
                name_maybe: name.unwrap_or(Vec::new()),
              }))
            ])}]),
            modd_one: Vec::from([self.vma]),
            base_one: Vec::from([vma_start]),
            base_end_one: Vec::from([vma_end]),
          }))
        }
        else if let Some((mm_addr, start_brk, brk, start_stack)) = { (); ((
          read_to_u64(self.memory, self.vma + self.kernelinfo.vma.vm_mm_offset).ok()
          .and_then(|mm_addr|{
            let start_brk = mm_addr.checked_add(self.kernelinfo.mm.start_brk_offset).and_then(|mm_addr| read_to_u64(self.memory, mm_addr).ok());
            let brk = mm_addr.checked_add(self.kernelinfo.mm.brk_offset).and_then(|mm_addr| read_to_u64(self.memory, mm_addr).ok());
            let start_stack = mm_addr.checked_add(self.kernelinfo.mm.start_stack_offset).and_then(|mm_addr| read_to_u64(self.memory, mm_addr).ok());
            if let (Some(start_brk), Some(brk), Some(start_stack)) = (start_brk, brk, start_stack){ Some((mm_addr, start_brk, brk, start_stack)) } else { None }
          })
        )) }{ Some((self.mapper)(self.memory, fbs::ComRecvTypeModmapTypeData{
          kind_one: Vec::from([fbs::ComRecvTypeModmapKind{ value_one: Vec::from([{
            if vma_start <= start_brk && vma_end >= brk{ fbs::ComRecvTypeModmapKindValue::ComRecvTypeModmapKindHeap(Box::new(fbs::ComRecvTypeModmapKindHeap{})) }
            else if vma_start <= start_stack && vma_end >= start_stack{ fbs::ComRecvTypeModmapKindValue::ComRecvTypeModmapKindStack(Box::new(fbs::ComRecvTypeModmapKindStack{})) }
            else{ fbs::ComRecvTypeModmapKindValue::ComRecvTypeModmapKindUnknown(Box::new(fbs::ComRecvTypeModmapKindUnknown{})) }
          }])}]),
          modd_one: Vec::from([self.vma]),
          base_one: Vec::from([vma_start]),
          base_end_one: Vec::from([vma_end]),
        })) }
        else { Some(None) }
      } else { None }
    };
    if ret.is_some(){
      if self.vma_first.is_none(){ self.vma_first = Some(self.vma); }
      if let Some(next) = {
        self.vma.checked_add(self.kernelinfo.vma.vm_next_offset)
        .and_then(|v|{
          let mut buf = [0u8;8];
          if super::machine::MemoryReader::read_into(self.memory, v, &mut buf).is_ok(){ Some(u64::from_le_bytes(buf)) } else { None }
        })
      }{ self.vma = next; }
    }
    ret
  }
}
impl<
  'a, 
  Memory: super::machine::MemoryReader,
  MapperFn: FnMut(&mut Memory, fbs::ComRecvTypeModmapTypeData)->Option<Mapper>,
  Mapper,
> std::convert::TryFrom<(&'a mut Memory, &'a kernelinfo::Data<u64>, &'a mut MapperFn, u64)> for ModmapIter<'a, Memory, MapperFn, Mapper>{
  type Error = (&'static str, u32, u32, String);
  fn try_from((memory, kernelinfo, mapper, taskd): (&'a mut Memory, &'a kernelinfo::Data<u64>, &'a mut MapperFn, u64)) -> Result<Self, Self::Error> {
    taskd.checked_add(kernelinfo.task.mm_offset)
    .and_then(|v|{
      let mut buf = [0u8;8];
      if super::machine::MemoryReader::read_into(memory, v, &mut buf).is_ok(){
        let buf = u64::from_le_bytes(buf);
        Some((memory, buf))
      } else { None }
    })
    .and_then(|(mem, v)| v.checked_add(kernelinfo.mm.mmap_offset).map(|v| (mem, v)))
    .and_then(|(mem, v)|{
      let mut buf = [0u8;8];
      if super::machine::MemoryReader::read_into(mem, v, &mut buf).is_ok(){
        let buf = u64::from_le_bytes(buf);
        Some((mem, buf))
      } else { None }
    })
    .map(|(memory, vma)|{
      Self{ memory, mapper, kernelinfo, vma_first: None, vma, }
    })
    .ok_or((file!(), line!(), column!(), String::new()))
  }
}