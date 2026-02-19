#[derive(Clone, Default, Debug)] pub struct Task<T>{
  pub mm_offset: T,
  pub per_cpu_offsets_addr: T,
  pub current_task_addr: T,
  pub tgid_offset: T,
  pub start_time_offset: T,
  pub comm_offset: T,
  pub comm_size: T,
  pub real_parent_offset: T,
}
#[derive(Clone, Default, Debug)] pub struct Mm<T>{ 
  pub mmap_offset: T,
  pub start_brk_offset: T,
  pub brk_offset: T,
  pub start_stack_offset: T,
}
#[derive(Clone, Default, Debug)] pub struct Vma<T>{
  pub vm_next_offset: T,
  pub vm_start_offset: T,
  pub vm_end_offset: T,
  pub vm_file_offset: T,
  pub vm_mm_offset: T,
}
#[derive(Clone, Default, Debug)] pub struct Fs<T>{ pub f_path_dentry_offset: T }
#[derive(Clone, Default, Debug)] pub struct Path<T>{
  pub d_parent_offset: T,
  pub d_name_offset: T,
  pub d_op_offset: T,
  pub d_dname_offset: T,
}
#[derive(Clone, Default, Debug)] pub struct Qstr<T>{ pub size: T }
#[derive(Clone, Default, Debug)] pub struct Data<T>{
  pub task: Task<T>,
  pub mm: Mm<T>,
  pub vma: Vma<T>,
  pub fs: Fs<T>,
  pub qstr: Qstr<T>,
  pub path: Path<T>,
}
impl<T: std::io::Read> std::convert::TryFrom::<std::io::BufReader<T>> for Data<u64>{
  type Error = String;
  fn try_from(file: std::io::BufReader<T>) -> Result<Self, Self::Error> {
    let mut ret = Data{
      task: Task{
        mm_offset: None,
        per_cpu_offsets_addr: None,
        current_task_addr: None,
        tgid_offset: None,
        start_time_offset: None,
        comm_offset: None,
        comm_size: None,
        real_parent_offset: None,
      },
      mm: Mm{ mmap_offset: None, start_brk_offset: None, brk_offset: None, start_stack_offset: None },
      vma: Vma{
        vm_next_offset: None,
        vm_start_offset: None,
        vm_end_offset: None,
        vm_file_offset: None,
        vm_mm_offset: None,
      },
      fs: Fs{ f_path_dentry_offset: None },
      qstr: Qstr{ size: None, },
      path: Path{
        d_parent_offset: None,
        d_name_offset: None,
        d_op_offset: None,
        d_dname_offset: None,
      }
    };
    for file in std::io::BufRead::lines(file).filter_map(|v| v.ok()){
      let (key, value) = (file.split("=").nth(0).map(|v| v.trim().to_string()), file.split("=").nth(1).map(|v| v.trim()).and_then(|v| u64::from_str_radix(v, 10).ok()));
      if let (Some(key), Some(value)) = (key, value){ match key.as_str(){
        "task.mm_offset" => ret.task.mm_offset = Some(value),
        "task.per_cpu_offsets_addr" => ret.task.per_cpu_offsets_addr = Some(value),
        "task.current_task_addr" => ret.task.current_task_addr = Some(value),
        "task.tgid_offset" => ret.task.tgid_offset = Some(value),
        "task.start_time_offset" => ret.task.start_time_offset = Some(value),
        "task.comm_offset" => ret.task.comm_offset = Some(value),
        "task.comm_size" => ret.task.comm_size = Some(value),
        "task.real_parent_offset" => ret.task.real_parent_offset = Some(value),
        "mm.mmap_offset" => ret.mm.mmap_offset = Some(value),
        "mm.start_brk_offset" => ret.mm.start_brk_offset = Some(value),
        "mm.brk_offset" => ret.mm.brk_offset = Some(value),
        "mm.start_stack_offset" => ret.mm.start_stack_offset = Some(value),
        "vma.vm_next_offset" => ret.vma.vm_next_offset = Some(value),
        "vma.vm_start_offset" => ret.vma.vm_start_offset = Some(value),
        "vma.vm_end_offset" => ret.vma.vm_end_offset = Some(value),
        "vma.vm_file_offset" => ret.vma.vm_file_offset = Some(value),
        "vma.vm_mm_offset" => ret.vma.vm_mm_offset = Some(value),
        "fs.f_path_dentry_offset" => ret.fs.f_path_dentry_offset = Some(value),
        "qstr.size" => ret.qstr.size = Some(value),
        "path.d_parent_offset" => ret.path.d_parent_offset = Some(value),
        "path.d_name_offset" => ret.path.d_name_offset = Some(value),
        "path.d_op_offset" => ret.path.d_op_offset = Some(value),
        "path.d_dname_offset" => ret.path.d_dname_offset = Some(value),
        _=>{},
      }}
    }
    if let Data{
      task: Task{
        mm_offset: Some(mm_offset),
        per_cpu_offsets_addr: Some(per_cpu_offsets_addr),
        current_task_addr: Some(current_task_addr),
        tgid_offset: Some(tgid_offset),
        start_time_offset: Some(start_time_offset),
        comm_offset: Some(comm_offset),
        comm_size: Some(comm_size),
        real_parent_offset: Some(real_parent_offset),
      },
      mm: Mm{ mmap_offset: Some(mmap_offset), start_brk_offset: Some(start_brk_offset), brk_offset: Some(brk_offset), start_stack_offset: Some(start_stack_offset) },
      vma: Vma{
        vm_next_offset: Some(vm_next_offset),
        vm_start_offset: Some(vm_start_offset),
        vm_end_offset: Some(vm_end_offset),
        vm_file_offset: Some(vm_file_offset),
        vm_mm_offset: Some(vm_mm_offset)
      },
      fs: Fs{ f_path_dentry_offset: Some(f_path_dentry_offset) },
      qstr: Qstr{ size: Some(size), },
      path: Path{
        d_parent_offset: Some(d_parent_offset),
        d_name_offset: Some(d_name_offset),
        d_op_offset: Some(d_op_offset),
        d_dname_offset: Some(d_dname_offset),
      }
    } = ret{
      Ok(Data{
        task: Task{
          mm_offset,
          per_cpu_offsets_addr,
          current_task_addr,
          tgid_offset,
          start_time_offset,
          comm_offset,
          comm_size,
          real_parent_offset,
        },
        mm: Mm{ mmap_offset, start_brk_offset, brk_offset, start_stack_offset },
        vma: Vma{
          vm_next_offset,
          vm_start_offset,
          vm_end_offset,
          vm_file_offset,
          vm_mm_offset,
        },
        fs: Fs{ f_path_dentry_offset },
        qstr: Qstr{ size },
        path: Path{
          d_parent_offset,
          d_name_offset,
          d_op_offset,
          d_dname_offset,
        }
      })
    } else { Err(format!("{:?}", ret)) }
  }
}