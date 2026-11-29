#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_12031e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12031e20); }
 let mut pc: u32 = 0x12031e20;
 loop { match pc {
 0x12031e20 => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204145cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12031e3d; continue; }
  pc = 0x12031e37; continue;
 }
 0x12031e37 => {
  { let v = cpu.st(0) - cpu.rf32(0x120412b8u32); cpu.set_st(0, v); }
  pc = 0x12031e3d; continue;
 }
 0x12031e3d => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041458u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12031e56; continue; }
  pc = 0x12031e50; continue;
 }
 0x12031e50 => {
  { let v = cpu.st(0) + cpu.rf32(0x120412b8u32); cpu.set_st(0, v); }
  pc = 0x12031e56; continue;
 }
 0x12031e56 => {
  { let v = cpu.st(0) - cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12031e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12031e70); }
 let mut pc: u32 = 0x12031e70;
 loop { match pc {
 0x12031e70 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204145cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12031e98; continue; }
  pc = 0x12031e85; continue;
 }
 0x12031e85 => {
  { let v = cpu.st(0) - cpu.rf32(0x120412b8u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204145cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x12031e85; continue; }
  pc = 0x12031e98; continue;
 }
 0x12031e98 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x12041458u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12031eb8; continue; }
  pc = 0x12031ea5; continue;
 }
 0x12031ea5 => {
  { let v = cpu.st(0) + cpu.rf32(0x120412b8u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041458u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x12031ea5; continue; }
  pc = 0x12031eb8; continue;
 }
 0x12031eb8 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12031ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12031ec0); }
 let mut pc: u32 = 0x12031ec0;
 loop { match pc {
 0x12031ec0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12031ed6); f_12031e70(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12031ee9); f_12031e70(cpu);
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12031ef9); f_12031e70(cpu);
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12031f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12031f10); }
 let mut pc: u32 = 0x12031f10;
 loop { match pc {
 0x12031f10 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041460u32); cpu.set_st(0, v); }
  cpu.push(0x12031f1f); f_120340b0(cpu);
  { let v: u32 = cpu.and32(cpu.eax, 0xffffu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x4u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041220u32); cpu.set_st(0, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12031f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12031f40); }
 let mut pc: u32 = 0x12031f40;
 loop { match pc {
 0x12031f40 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12031f4a); f_12031f10(cpu);
  { let a = cpu.st(0); let b = cpu.rf64(0x12041470u32); cpu.fcom(a, b);  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12031f60; continue; }
  pc = 0x12031f5a; continue;
 }
 0x12031f5a => {
  { let v = cpu.st(0) - cpu.rf64(0x12041468u32); cpu.set_st(0, v); }
  pc = 0x12031f60; continue;
 }
 0x12031f60 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12031f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12031f70); }
 let mut pc: u32 = 0x12031f70;
 loop { match pc {
 0x12031f70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12031fbd; continue; }
  pc = 0x12031fa1; continue;
 }
 0x12031fa1 => {
  { let v = cpu.rf32(0x1204116cu32); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  pc = 0x12031fbd; continue;
 }
 0x12031fbd => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12031fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12031fc0); }
 let mut pc: u32 = 0x12031fc0;
 loop { match pc {
 0x12031fc0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12032012; continue; }
  pc = 0x12031ff1; continue;
 }
 0x12031ff1 => {
  { let v = cpu.rf32(0x1204116cu32); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12032012 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032030); }
 let mut pc: u32 = 0x12032030;
 loop { match pc {
 0x12032030 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032070); }
 let mut pc: u32 = 0x12032070;
 loop { match pc {
 0x12032070 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120320a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120320a0); }
 let mut pc: u32 = 0x120320a0;
 loop { match pc {
 0x120320a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x1ffu32; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 9u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 17u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx.wrapping_sub(0x10u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.sar32(cpu.eax, 22u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1ffu32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v = (cpu.r32(0x4u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032120); }
 let mut pc: u32 = 0x12032120;
 loop { match pc {
 0x12032120 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032180); }
 let mut pc: u32 = 0x12032180;
 loop { match pc {
 0x12032180 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041178u32); cpu.fcom(a, b);  }
  { let v = cpu.st(0); cpu.wf64(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x120321b0; continue; }
  pc = 0x1203219c; continue;
 }
 0x1203219c => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3ff00000u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x120321cd; continue;
 }
 0x120321b0 => {
  { let a = cpu.st(0); let b = cpu.rf64(0x12041488u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x120321cd; continue; }
  pc = 0x120321bd; continue;
 }
 0x120321bd => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xbff00000u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x120321cd; continue;
 }
 0x120321cd => {
  { let v = cpu.rf64(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  cpu.push(0x120321d6); f_12035400(cpu);
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041480u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.st(0) * cpu.rf64(0x120412e0u32); cpu.set_st(0, v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x1203221b; continue; }
  pc = 0x120321f5; continue;
 }
 0x120321f5 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x120412e0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0) * cpu.rf64(0x120412e0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203221b => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0) * cpu.rf64(0x12041478u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032240); }
 let mut pc: u32 = 0x12032240;
 loop { match pc {
 0x12032240 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf64(0x12041178u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0x12041178u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0x12041178u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032320); }
 let mut pc: u32 = 0x12032320;
 loop { match pc {
 0x12032320 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0x4u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041448u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12032388; continue; }
  pc = 0x12032359; continue;
 }
 0x12032359 => {
  { let v = cpu.rf64(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x120323f4; continue;
 }
 0x12032388 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x120323d9; continue; }
  pc = 0x12032393; continue;
 }
 0x12032393 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x120323d9; continue; }
  pc = 0x120323a0; continue;
 }
 0x120323a0 => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x120323d9; continue; }
  pc = 0x120323ad; continue;
 }
 0x120323ad => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x120323d9; continue; }
  pc = 0x120323ba; continue;
 }
 0x120323ba => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120323d9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x120323f4; continue;
 }
 0x120323f4 => {
  { let v = cpu.rf64(0x12041178u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf64(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041490u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12032446; continue; }
  pc = 0x1203240b; continue;
 }
 0x1203240b => {
  { let v = cpu.rf64(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  cpu.push(0x12032414); f_12035110(cpu);
  { let v = cpu.st(0); cpu.wf64(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf64(0x12041178u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(2) * cpu.st(0); cpu.set_st(2, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf64(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x12032454; continue;
 }
 0x12032446 => {
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf64(0x12041178u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x12032454; continue;
 }
 0x12032454 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120324a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120324a0); }
 let mut pc: u32 = 0x120324a0;
 loop { match pc {
 0x120324a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032590); }
 let mut pc: u32 = 0x12032590;
 loop { match pc {
 0x12032590 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041498u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x12196294u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1219629cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041498u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x121962a0u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x12196284u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041498u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x12196298u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1219627cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196284u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1219629cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196284u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196294u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x121962a0u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196298u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x121962a0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x1219629cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1219627cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196294u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196298u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x121962a0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196294u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1219627cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1219629cu32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196298u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196284u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1219627cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x121962a0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x1219629cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x12196298u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196294u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1219627cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x121962a0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196294u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x12196298u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1219629cu32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1219627cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196284u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120326c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120326c0); }
 let mut pc: u32 = 0x120326c0;
 loop { match pc {
 0x120326c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041498u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x121962a4u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1219628cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041498u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x12196288u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x12196290u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x12032729; continue; }
  pc = 0x12032701; continue;
 }
 0x12032701 => {
  { let v = cpu.rf32(0x12196290u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1219628cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196290u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x121962a4u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196288u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x12032729; continue;
 }
 0x12032729 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203273d; continue; }
  pc = 0x12032735; continue;
 }
 0x12032735 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x12032808; continue; }
  pc = 0x1203273d; continue;
 }
 0x1203273d => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041498u32); cpu.set_st(0, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x12196278u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x12196280u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x120327b0; continue; }
  pc = 0x1203275c; continue;
 }
 0x1203275c => {
  { let v = cpu.rf32(0x12196278u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196288u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x1219628cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x12196280u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x121962a4u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196278u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196288u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x121962a4u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x12196280u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1219628cu32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196278u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196290u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x120327b0; continue;
 }
 0x120327b0 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x12032808; continue; }
  pc = 0x120327b4; continue;
 }
 0x120327b4 => {
  { let v = cpu.rf32(0x12196280u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196288u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x1219628cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x12196278u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x121962a4u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196280u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196288u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x121962a4u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x12196278u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1219628cu32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12196280u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12196290u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  pc = 0x12032808; continue;
 }
 0x12032808 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032810); }
 let mut pc: u32 = 0x12032810;
 loop { match pc {
 0x12032810 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  pc = 0x12032827; continue;
 }
 0x12032827 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12032842; continue; }
  pc = 0x1203283a; continue;
 }
 0x1203283a => {
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  pc = 0x12032844; continue;
 }
 0x12032842 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x12032844; continue;
 }
 0x12032844 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x12032827; continue; }
  pc = 0x1203284d; continue;
 }
 0x1203284d => {
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0xcu32.wrapping_add(cpu.esp).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203287d); f_12031d90(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12032883); f_12031f70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032890); }
 let mut pc: u32 = 0x12032890;
 loop { match pc {
 0x12032890 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1219ea88u32); cpu.push(0x1203289e); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120328b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120328b0); }
 let mut pc: u32 = 0x120328b0;
 loop { match pc {
 0x120328b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120328f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120328f0); }
 let mut pc: u32 = 0x120328f0;
 loop { match pc {
 0x120328f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032900); }
 let mut pc: u32 = 0x12032900;
 loop { match pc {
 0x12032900 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032950); }
 let mut pc: u32 = 0x12032950;
 loop { match pc {
 0x12032950 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120329d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120329d0); }
 let mut pc: u32 = 0x120329d0;
 loop { match pc {
 0x120329d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120329e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120329e0); }
 let mut pc: u32 = 0x120329e0;
 loop { match pc {
 0x120329e0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xfffffff9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032a10); }
 let mut pc: u32 = 0x12032a10;
 loop { match pc {
 0x12032a10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032a20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032a20); }
 let mut pc: u32 = 0x12032a20;
 loop { match pc {
 0x12032a20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x12032a91; continue; }
  pc = 0x12032a35; continue;
 }
 0x12032a35 => {
  { let v: u32 = 0x0u32; cpu.w32(0x1219eea0u32, v); }
  { let v: u32 = 0x120328b0u32; cpu.w32(0x1219ea90u32, v); }
  { let v: u32 = 0x120328f0u32; cpu.w32(0x1219ea88u32, v); }
  { let v: u32 = 0x12032900u32; cpu.w32(0x1219ea7cu32, v); }
  { let v: u32 = 0x120328f0u32; cpu.w32(0x1219ea8cu32, v); }
  { let v: u32 = 0x12032950u32; cpu.w32(0x1219ea94u32, v); }
  { let v: u32 = 0x120329d0u32; cpu.w32(0x1219ea84u32, v); }
  { let v: u32 = 0x120329e0u32; cpu.w32(0x1219ea80u32, v); }
  { let v: u32 = 0x12032a10u32; cpu.w32(0x1219ea78u32, v); }
  pc = 0x12032aeb; continue;
 }
 0x12032a91 => {
  { let v: u32 = 0x1u32; cpu.w32(0x1219eea0u32, v); }
  { let v: u32 = 0x120328f0u32; cpu.w32(0x1219ea90u32, v); }
  { let v: u32 = 0x120328b0u32; cpu.w32(0x1219ea88u32, v); }
  { let v: u32 = 0x120328f0u32; cpu.w32(0x1219ea7cu32, v); }
  { let v: u32 = 0x12032900u32; cpu.w32(0x1219ea8cu32, v); }
  { let v: u32 = 0x120329d0u32; cpu.w32(0x1219ea94u32, v); }
  { let v: u32 = 0x12032950u32; cpu.w32(0x1219ea84u32, v); }
  { let v: u32 = 0x12032a10u32; cpu.w32(0x1219ea80u32, v); }
  { let v: u32 = 0x120329e0u32; cpu.w32(0x1219ea78u32, v); }
  pc = 0x12032aeb; continue;
 }
 0x12032aeb => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032af0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032af0); }
 let mut pc: u32 = 0x12032af0;
 loop { match pc {
 0x12032af0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1219e6b8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 14u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x121962a8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1219e6b8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1219e6b8u32, v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12032b2f); f_12034b92(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032b40); }
 let mut pc: u32 = 0x12032b40;
 loop { match pc {
 0x12032b40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x1219eaa0u32, v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12032b83; continue; }
  pc = 0x12032b70; continue;
 }
 0x12032b70 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1219eaa0u32; cpu.eax = v; }
  pc = 0x12032da8; continue;
 }
 0x12032b83 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12032c71; continue; }
  pc = 0x12032b90; continue;
 }
 0x12032b90 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12032b9d); f_12032db0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12032bbc; continue; }
  pc = 0x12032ba9; continue;
 }
 0x12032ba9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1219eaa0u32; cpu.eax = v; }
  pc = 0x12032da8; continue;
 }
 0x12032bbc => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12032bda; continue; }
  pc = 0x12032bc2; continue;
 }
 0x12032bc2 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12032bda; continue; }
  pc = 0x12032bc8; continue;
 }
 0x12032bc8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1219eaa0u32; cpu.eax = v; }
  pc = 0x12032da8; continue;
 }
 0x12032bda => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x2fu32); }
  if !cpu.zf { pc = 0x12032c17; continue; }
  pc = 0x12032be9; continue;
 }
 0x12032be9 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2fu32); }
  if !cpu.zf { pc = 0x12032c17; continue; }
  pc = 0x12032bf5; continue;
 }
 0x12032bf5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x12032c15; continue; }
  pc = 0x12032bff; continue;
 }
 0x12032bff => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xau32); }
  if cpu.zf { pc = 0x12032c15; continue; }
  pc = 0x12032c0a; continue;
 }
 0x12032c0a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12032bf5; continue;
 }
 0x12032c15 => {
  pc = 0x12032c6c; continue;
 }
 0x12032c17 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x2fu32); }
  if !cpu.zf { pc = 0x12032c6a; continue; }
  pc = 0x12032c1d; continue;
 }
 0x12032c1d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x2au32); }
  if !cpu.zf { pc = 0x12032c6a; continue; }
  pc = 0x12032c29; continue;
 }
 0x12032c29 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12032c55; continue; }
  pc = 0x12032c33; continue;
 }
 0x12032c33 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x2au32); }
  if !cpu.zf { pc = 0x12032c4a; continue; }
  pc = 0x12032c3e; continue;
 }
 0x12032c3e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x2fu32); }
  if cpu.zf { pc = 0x12032c55; continue; }
  pc = 0x12032c4a; continue;
 }
 0x12032c4a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12032c29; continue;
 }
 0x12032c55 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x12032c68; continue; }
  pc = 0x12032c5f; continue;
 }
 0x12032c5f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12032c68; continue;
 }
 0x12032c68 => {
  pc = 0x12032c6c; continue;
 }
 0x12032c6a => {
  pc = 0x12032c71; continue;
 }
 0x12032c6c => {
  pc = 0x12032b83; continue;
 }
 0x12032c71 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x22u32); }
  if !cpu.zf { pc = 0x12032ce3; continue; }
  pc = 0x12032c77; continue;
 }
 0x12032c77 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12032c80; continue;
 }
 0x12032c80 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x12032ce3; continue; }
  pc = 0x12032c89; continue;
 }
 0x12032c89 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x22u32); }
  if cpu.zf { pc = 0x12032ca7; continue; }
  pc = 0x12032ca1; continue;
 }
 0x12032ca1 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12032cc3; continue; }
  pc = 0x12032ca7; continue;
 }
 0x12032ca7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1219eaa0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1219eaa0u32; cpu.eax = v; }
  pc = 0x12032da8; continue;
 }
 0x12032cc3 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x400u32); }
  if (cpu.sf == cpu.of) { pc = 0x12032ce1; continue; }
  pc = 0x12032ccc; continue;
 }
 0x12032ccc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1219eaa0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12032ce1; continue;
 }
 0x12032ce1 => {
  pc = 0x12032c80; continue;
 }
 0x12032ce3 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12032cfa; continue; }
  pc = 0x12032ce9; continue;
 }
 0x12032ce9 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x7bu32); }
  if cpu.zf { pc = 0x12032cf5; continue; }
  pc = 0x12032cef; continue;
 }
 0x12032cef => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x7du32); }
  if !cpu.zf { pc = 0x12032cfa; continue; }
  pc = 0x12032cf5; continue;
 }
 0x12032cf5 => {
  pc = 0x12032d81; continue;
 }
 0x12032cfa => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x400u32); }
  if (cpu.sf == cpu.of) { pc = 0x12032d5b; continue; }
  pc = 0x12032d0c; continue;
 }
 0x12032d0c => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x5cu32); }
  if !cpu.zf { pc = 0x12032d32; continue; }
  pc = 0x12032d12; continue;
 }
 0x12032d12 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x6eu32); }
  if !cpu.zf { pc = 0x12032d32; continue; }
  pc = 0x12032d1d; continue;
 }
 0x12032d1d => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0xau8; cpu.w8(0x1219eaa0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12032d3e; continue;
 }
 0x12032d32 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x1219eaa0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12032d3e; continue;
 }
 0x12032d3e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if !cpu.zf { pc = 0x12032d5b; continue; }
  pc = 0x12032d4d; continue;
 }
 0x12032d4d => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x7bu32); }
  if cpu.zf { pc = 0x12032d59; continue; }
  pc = 0x12032d53; continue;
 }
 0x12032d53 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x7du32); }
  if !cpu.zf { pc = 0x12032d5b; continue; }
  pc = 0x12032d59; continue;
 }
 0x12032d59 => {
  pc = 0x12032d81; continue;
 }
 0x12032d5b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0xau32); }
  if !cpu.zf { pc = 0x12032d77; continue; }
  pc = 0x12032d6a; continue;
 }
 0x12032d6a => {
  { let v: u32 = cpu.r32(0x1219e2a8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1219e2a8u32, v); }
  pc = 0x12032d77; continue;
 }
 0x12032d77 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x20u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12032ce3; continue; }
  pc = 0x12032d81; continue;
 }
 0x12032d81 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x400u32); }
  if !cpu.zf { pc = 0x12032d91; continue; }
  pc = 0x12032d8a; continue;
 }
 0x12032d8a => {
  { let v: u32 = 0x0u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12032d91; continue;
 }
 0x12032d91 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1219eaa0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1219eaa0u32; cpu.eax = v; }
  pc = 0x12032da8; continue;
 }
 0x12032da8 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032db0); }
 let mut pc: u32 = 0x12032db0;
 loop { match pc {
 0x12032db0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x12032db4; continue;
 }
 0x12032db4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x20u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12032df6; continue; }
  pc = 0x12032dc3; continue;
 }
 0x12032dc3 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12032dcd; continue; }
  pc = 0x12032dc9; continue;
 }
 0x12032dc9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12032df9; continue;
 }
 0x12032dcd => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xau32); }
  if !cpu.zf { pc = 0x12032deb; continue; }
  pc = 0x12032dd3; continue;
 }
 0x12032dd3 => {
  { let v: u32 = cpu.r32(0x1219e2a8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1219e2a8u32, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12032deb; continue;
 }
 0x12032deb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12032db4; continue;
 }
 0x12032df6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x12032df9; continue;
 }
 0x12032df9 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032e00); }
 let mut pc: u32 = 0x12032e00;
 loop { match pc {
 0x12032e00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12032e18; continue; }
  pc = 0x12032e09; continue;
 }
 0x12032e09 => {
  { let v = 0x1204aa4cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x12032e15); f_12022640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x12032e18; continue;
 }
 0x12032e18 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x12032e2d; continue; }
  pc = 0x12032e1e; continue;
 }
 0x12032e1e => {
  { let v = 0x1204aa30u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x12032e2a); f_12022640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x12032e2d; continue;
 }
 0x12032e2d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x1u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12032e41); f_12034930(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032e50); }
 let mut pc: u32 = 0x12032e50;
 loop { match pc {
 0x12032e50 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  pc = 0x12032e56; continue;
 }
 0x12032e56 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12032e8e; continue; }
  pc = 0x12032e8a; continue;
 }
 0x12032e8a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12032ee8; continue;
 }
 0x12032e8e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x12032edc; continue; }
  pc = 0x12032e96; continue;
 }
 0x12032e96 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x12032eab; continue; }
  pc = 0x12032e9c; continue;
 }
 0x12032e9c => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12032eab; continue; }
  pc = 0x12032ea2; continue;
 }
 0x12032ea2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12032eab; continue;
 }
 0x12032eab => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x12032ec0; continue; }
  pc = 0x12032eb1; continue;
 }
 0x12032eb1 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12032ec0; continue; }
  pc = 0x12032eb7; continue;
 }
 0x12032eb7 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x20u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12032ec0; continue;
 }
 0x12032ec0 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if (cpu.sf == cpu.of) { pc = 0x12032ecd; continue; }
  pc = 0x12032ec8; continue;
 }
 0x12032ec8 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x12032ee8; continue;
 }
 0x12032ecd => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12032edc; continue; }
  pc = 0x12032ed5; continue;
 }
 0x12032ed5 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x12032ee8; continue;
 }
 0x12032edc => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12032e56; continue; }
  pc = 0x12032ee6; continue;
 }
 0x12032ee6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12032ee8; continue;
 }
 0x12032ee8 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032ef0); }
 let mut pc: u32 = 0x12032ef0;
 loop { match pc {
 0x12032ef0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x1869fu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12032f05); f_12032e50(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032f10); }
 let mut pc: u32 = 0x12032f10;
 loop { match pc {
 0x12032f10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x10008u32; cpu.eax = v; }
  cpu.push(0x12032f1d); f_12034880(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffefff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffefff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffff0000u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12032f3d); f_12034b92(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffefffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xfffefff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffefffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if (cpu.sf != cpu.of) { pc = 0x12032f73; continue; }
  pc = 0x12032f5b; continue;
 }
 0x12032f5b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffefffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1204aa64u32; cpu.push(v); }
  cpu.push(0x12032f70); f_12022680(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x12032f73; continue;
 }
 0x12032f73 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(0x1u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xffff0000u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12032f8a); f_12034930(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12032fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12032fa0); }
 let mut pc: u32 = 0x12032fa0;
 loop { match pc {
 0x12032fa0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x218u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12032fb6; continue; }
  pc = 0x12032fb0; continue;
 }
 0x12032fb0 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12032fc0; continue; }
  pc = 0x12032fb6; continue;
 }
 0x12032fb6 => {
  { let v: u32 = 0x12161c98u32; cpu.eax = v; }
  pc = 0x120331a7; continue;
 }
 0x12032fc0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffffu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x400u32); }
  if cpu.cf { pc = 0x12032fe6; continue; }
  pc = 0x12032fd7; continue;
 }
 0x12032fd7 => {
  { let v = 0x1204aa88u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12032fe3); f_12022640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x12032fe6; continue;
 }
 0x12032fe6 => {
  { let v: u32 = cpu.r32(0x1219e2b4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1219e2b4u32, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x5cu32); }
  if !cpu.zf { pc = 0x12033007; continue; }
  pc = 0x12032ffe; continue;
 }
 0x12032ffe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12033007; continue;
 }
 0x12033007 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x120331a7; continue; }
  pc = 0x12033014; continue;
 }
 0x12033014 => {
  { let v: u32 = 0xfffffe00u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffdfcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12033020; continue;
 }
 0x12033020 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x5cu32); }
  if cpu.zf { pc = 0x12033066; continue; }
  pc = 0x1203302b; continue;
 }
 0x1203302b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203303f; continue; }
  pc = 0x12033035; continue;
 }
 0x12033035 => {
  { let v: u32 = 0x12161c98u32; cpu.eax = v; }
  pc = 0x120331a7; continue;
 }
 0x1203303f => {
  { let v: u32 = cpu.r32(0xfffffdfcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xfffffdfcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffdfcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12033020; continue;
 }
 0x12033066 => {
  { let v: u32 = cpu.r32(0xfffffdfcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1219e2b4u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 9u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1219e2b8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffdfcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203308d; continue;
 }
 0x1203308d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x5cu32); }
  if cpu.zf { pc = 0x120330dd; continue; }
  pc = 0x12033098; continue;
 }
 0x12033098 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120330dd; continue; }
  pc = 0x120330a2; continue;
 }
 0x120330a2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x120330b6; continue; }
  pc = 0x120330ac; continue;
 }
 0x120330ac => {
  { let v: u32 = 0x12161c98u32; cpu.eax = v; }
  pc = 0x120331a7; continue;
 }
 0x120330b6 => {
  { let v: u32 = cpu.r32(0xfffffdfcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffdfcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffdfcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203308d; continue;
 }
 0x120330dd => {
  { let v: u32 = cpu.r32(0xfffffdfcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xfffffe00u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffdf8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffdf4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120330fb; continue;
 }
 0x120330fb => {
  { let v: u32 = cpu.r32(0xfffffdf4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffdf3u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffdf8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x12033159; continue; }
  pc = 0x12033113; continue;
 }
 0x12033113 => {
  { cpu.sub8(cpu.r8(0xfffffdf3u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x1203314d; continue; }
  pc = 0x1203311c; continue;
 }
 0x1203311c => {
  { let v: u32 = cpu.r32(0xfffffdf4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffdf2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffdf8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x12033159; continue; }
  pc = 0x12033136; continue;
 }
 0x12033136 => {
  { let v: u32 = cpu.r32(0xfffffdf4u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffdf4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffdf8u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffdf8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xfffffdf2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x120330fb; continue; }
  pc = 0x1203314d; continue;
 }
 0x1203314d => {
  { let v: u32 = 0x0u32; cpu.w32(0xfffffdecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12033164; continue;
 }
 0x12033159 => {
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, 0xffffffffu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffdecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12033164; continue;
 }
 0x12033164 => {
  { let v: u32 = cpu.r32(0xfffffdecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffde8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffde8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12033188; continue; }
  pc = 0x12033179; continue;
 }
 0x12033179 => {
  { let v: u32 = cpu.r32(0x1219e2b4u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 9u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1219e2b8u32); cpu.eax = v; }
  pc = 0x120331a7; continue;
 }
 0x12033188 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x12033199; continue; }
  pc = 0x12033192; continue;
 }
 0x12033192 => {
  { let v: u32 = 0x12161c98u32; cpu.eax = v; }
  pc = 0x120331a7; continue;
 }
 0x12033199 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12033007; continue;
 }
 0x120331a7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120331b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120331b0); }
 let mut pc: u32 = 0x120331b0;
 loop { match pc {
 0x120331b0 => {
  cpu.push(0x120331b5); f_120331c0(cpu);
  pc = 0x120331f0; continue;
 }
 0x120331f0 => {
  { let v = 0x12033200u32; cpu.push(v); }
  cpu.push(0x120331fa); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120331c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120331c0); }
 let mut pc: u32 = 0x120331c0;
 loop { match pc {
 0x120331c0 => {
  { let v = 0x128u32; cpu.push(v); }
  { let v = 0x12033220u32; cpu.push(v); }
  { let v = 0x1219e6f0u32; cpu.push(v); }
  { let v = 0x1204956cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1204aab0u32; cpu.push(v); }
  { let v: u32 = 0x1219e6c0u32; cpu.ecx = v; }
  cpu.push(0x120331e5); f_1202b5b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033200); }
 let mut pc: u32 = 0x12033200;
 loop { match pc {
 0x1202b6a0 => {
  { let v: u32 = cpu.r32(0x12192760u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1202b6ea; continue; }
  pc = 0x1202b6ac; continue;
 }
 0x1202b6ac => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x12192760u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1202b6ea; continue; }
  pc = 0x1202b6d1; continue;
 }
 0x1202b6d1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x1202b6e3; continue; }
  pc = 0x1202b6d6; continue;
 }
 0x1202b6d6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x12192760u32); cpu.ecx = v; }
  pc = 0x1202b6e3; continue;
 }
 0x1202b6e3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1202b6d1; continue; }
  pc = 0x1202b6ea; continue;
 }
 0x1202b6ea => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1202b701; continue; }
  pc = 0x1202b6f1; continue;
 }
 0x1202b6f1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1202b6f7); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1202b701; continue;
 }
 0x1202b701 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033200 => {
  { let v: u8 = cpu.r8(0x1219e6ecu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1203321e; continue; }
  pc = 0x1203320c; continue;
 }
 0x1203320c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x1219e6ecu32, v); }
  { let v: u32 = 0x1219e6c0u32; cpu.ecx = v; }
  pc = 0x1202b6a0; continue;
 }
 0x1203321e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033220); }
 let mut pc: u32 = 0x12033220;
 loop { match pc {
 0x12033220 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1204081bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x128u32; cpu.push(v); }
  cpu.push(0x12033240); f_1202ba30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x12033269; continue; }
  pc = 0x12033253; continue;
 }
 0x12033253 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1203325a); f_12033340(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033269 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033280); }
 let mut pc: u32 = 0x12033280;
 loop { match pc {
 0x12033280 => {
  { let v: u32 = 0x1219e6c0u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033290); }
 let mut pc: u32 = 0x12033290;
 loop { match pc {
 0x12033290 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12040843u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x120414a0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x120332c1); f_120333c0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120332f9; continue; }
  pc = 0x120332cd; continue;
 }
 0x120332cd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x120332f2; continue; }
  pc = 0x120332d6; continue;
 }
 0x120332d6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120332f2; continue; }
  pc = 0x120332da; continue;
 }
 0x120332da => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120332e9; continue; }
  pc = 0x120332e0; continue;
 }
 0x120332e0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120332e6); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x120332e9; continue;
 }
 0x120332e9 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120332ef); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x120332f2; continue;
 }
 0x120332f2 => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x120332f9; continue;
 }
 0x120332f9 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12033308); f_1202bad0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033320); }
 let mut pc: u32 = 0x12033320;
 loop { match pc {
 0x12033320 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x12033328); f_12033290(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x12033338; continue; }
  pc = 0x1203332f; continue;
 }
 0x1203332f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12033335); f_1202ba70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x12033338; continue;
 }
 0x12033338 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033340); }
 let mut pc: u32 = 0x12033340;
 loop { match pc {
 0x12033340 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12040858u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12033364); f_1202baa0(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1203337a); f_12033f10(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = 0x120414a0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x120u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x11cu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120333c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120333c0); }
 let mut pc: u32 = 0x120333c0;
 loop { match pc {
 0x120333c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub8(cpu.r8(0x11cu32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x120333e3; continue; }
  pc = 0x120333cf; continue;
 }
 0x120333cf => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x120333e3; continue; }
  pc = 0x120333d9; continue;
 }
 0x120333d9 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x121a3a34u32); cpu.push(0x120333e0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x120333e3; continue;
 }
 0x120333e3 => {
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x120u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x11cu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033410); }
 let mut pc: u32 = 0x12033410;
 loop { match pc {
 0x12033410 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033420); }
 let mut pc: u32 = 0x12033420;
 loop { match pc {
 0x12033420 => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033440); }
 let mut pc: u32 = 0x12033440;
 loop { match pc {
 0x12033440 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.cf { pc = 0x1203344d; continue; }
  pc = 0x1203344a; continue;
 }
 0x1203344a => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203344d => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if cpu.zf { pc = 0x12033462; continue; }
  pc = 0x12033452; continue;
 }
 0x12033452 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x1203344a; continue; }
  pc = 0x12033459; continue;
 }
 0x12033459 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if !cpu.zf { pc = 0x12033452; continue; }
  pc = 0x12033462; continue;
 }
 0x12033462 => {
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033470); }
 let mut pc: u32 = 0x12033470;
 loop { match pc {
 0x12033470 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.cf { pc = 0x1203348f; continue; }
  pc = 0x1203347a; continue;
 }
 0x1203347a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1204aab8u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1203348c); f_12022640(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1203348f; continue;
 }
 0x1203348f => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033490); }
 let mut pc: u32 = 0x12033490;
 loop { match pc {
 0x12033490 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x12033499); f_12033470(cpu);
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x1203349d; continue;
 }
 0x1203349d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120334aa; continue; }
  pc = 0x120334a6; continue;
 }
 0x120334a6 => {
  { cpu.sub8((cpu.eax as u8), 0x2cu8); }
  if !cpu.zf { pc = 0x120334db; continue; }
  pc = 0x120334aa; continue;
 }
 0x120334aa => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x120334d2; continue; }
  pc = 0x120334b2; continue;
 }
 0x120334b2 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x120334cf; continue; }
  pc = 0x120334b6; continue;
 }
 0x120334b6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1204aaecu32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x120334cc); f_12022640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x120334cf; continue;
 }
 0x120334cf => {
  { let v: u32 = cpu.inc32(cpu.r32(0x18u32.wrapping_add(cpu.esi))); cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x120334d2; continue;
 }
 0x120334d2 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x120334d9); f_12033470(cpu);
  pc = 0x1203349d; continue;
 }
 0x120334db => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120334e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120334e0); }
 let mut pc: u32 = 0x120334e0;
 loop { match pc {
 0x120334e0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x12033505; continue; }
  pc = 0x120334ea; continue;
 }
 0x120334ea => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x3bu8); }
  if !cpu.zf { pc = 0x120334f4; continue; }
  pc = 0x120334f1; continue;
 }
 0x120334f1 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120334f4 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x12033505; continue; }
  pc = 0x120334f9; continue;
 }
 0x120334f9 => {
  { cpu.sub8((cpu.edx as u8), 0x2fu8); }
  if !cpu.zf { pc = 0x12033505; continue; }
  pc = 0x120334fe; continue;
 }
 0x120334fe => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x12033505; continue; }
  pc = 0x12033502; continue;
 }
 0x12033502 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033505 => {
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033510); }
 let mut pc: u32 = 0x12033510;
 loop { match pc {
 0x12033510 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203351e); f_12033490(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x12033525); f_120334e0(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12033543; continue; }
  pc = 0x12033529; continue;
 }
 0x12033529 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x12033530); f_12033440(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x12033538); f_12033490(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1203353f); f_120334e0(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x12033529; continue; }
  pc = 0x12033543; continue;
 }
 0x12033543 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033550); }
 let mut pc: u32 = 0x12033550;
 loop { match pc {
 0x12033550 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x12033565; continue; }
  pc = 0x1203355e; continue;
 }
 0x1203355e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x12033565 => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x12033569; continue;
 }
 0x12033569 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x20u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12033590; continue; }
  pc = 0x12033571; continue;
 }
 0x12033571 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if !cpu.zf { pc = 0x12033580; continue; }
  pc = 0x12033579; continue;
 }
 0x12033579 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1203355e; continue; }
  pc = 0x1203357d; continue;
 }
 0x1203357d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x18u32.wrapping_add(cpu.esi))); cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x12033580; continue;
 }
 0x12033580 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if !cpu.cf { pc = 0x1203355e; continue; }
  pc = 0x1203358b; continue;
 }
 0x1203358b => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x20u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12033571; continue; }
  pc = 0x12033590; continue;
 }
 0x12033590 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x12033597); f_120334e0(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x120335a8; continue; }
  pc = 0x1203359b; continue;
 }
 0x1203359b => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x120335a2); f_12033440(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x1203355e; continue; }
  pc = 0x120335a6; continue;
 }
 0x120335a6 => {
  pc = 0x12033569; continue;
 }
 0x120335a8 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120335b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120335b0); }
 let mut pc: u32 = 0x120335b0;
 loop { match pc {
 0x120335b0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x120335c7; continue; }
  pc = 0x120335bb; continue;
 }
 0x120335bb => {
  { let v: u8 = 0x0u8; cpu.w8(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x120335c7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x120335d3); f_12033510(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x22u8); }
  if !cpu.zf { pc = 0x120335e9; continue; }
  pc = 0x120335dc; continue;
 }
 0x120335dc => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x120335e4); f_12033710(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x120335e9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12033699; continue; }
  pc = 0x120335f7; continue;
 }
 0x120335f7 => {
  { cpu.sub8((cpu.eax as u8), 0x2cu8); }
  if cpu.zf { pc = 0x12033699; continue; }
  pc = 0x120335ff; continue;
 }
 0x120335ff => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x12033606); f_120334e0(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x12033699; continue; }
  pc = 0x1203360e; continue;
 }
 0x1203360e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x5cu8); }
  if !cpu.zf { pc = 0x12033658; continue; }
  pc = 0x12033618; continue;
 }
 0x12033618 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x12033658; continue; }
  pc = 0x12033620; continue;
 }
 0x12033620 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffdeu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x50u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12033654; continue; }
  pc = 0x12033631; continue;
 }
 0x12033631 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x120336b8u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x120336a4u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x12033640 => {
  { let v: u8 = 0xau8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1203365a; continue;
 }
 0x12033645 => {
  { let v: u8 = 0x27u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1203365a; continue;
 }
 0x1203364a => {
  { let v: u8 = 0x22u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1203365a; continue;
 }
 0x1203364f => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1203365a; continue;
 }
 0x12033654 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1203365a; continue;
 }
 0x12033658 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1203365a; continue;
 }
 0x1203365a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x11cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x12033685; continue; }
  pc = 0x1203366c; continue;
 }
 0x1203366c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1204ab10u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12033682); f_12022640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12033685; continue;
 }
 0x12033685 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x12033699; continue; }
  pc = 0x1203368f; continue;
 }
 0x1203368f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x120335f7; continue; }
  pc = 0x12033699; continue;
 }
 0x12033699 => {
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120336a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120336a4); }
 let mut pc: u32 = 0x120336a4;
 loop { match pc {
 0x120336a4 => {
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_12033710(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033710); }
 let mut pc: u32 = 0x12033710;
 loop { match pc {
 0x12033710 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12033725; continue; }
  pc = 0x1203371a; continue;
 }
 0x1203371a => {
  { let v: u8 = 0x0u8; cpu.w8(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x12033725 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12033731); f_12033510(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x22u8); }
  if cpu.zf { pc = 0x12033752; continue; }
  pc = 0x12033739; continue;
 }
 0x12033739 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1204abecu32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1203374f); f_12022640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12033752; continue;
 }
 0x12033752 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub8((cpu.ecx as u8), 0x22u8); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  if cpu.zf { pc = 0x12033832; continue; }
  pc = 0x12033771; continue;
 }
 0x12033771 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0xau8); }
  if !cpu.zf { pc = 0x12033792; continue; }
  pc = 0x12033779; continue;
 }
 0x12033779 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1204abb4u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1203378f); f_12022640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12033792; continue;
 }
 0x12033792 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x5cu8); }
  if !cpu.zf { pc = 0x120337dc; continue; }
  pc = 0x1203379c; continue;
 }
 0x1203379c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x120337dc; continue; }
  pc = 0x120337a4; continue;
 }
 0x120337a4 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffdeu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x50u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x120337d8; continue; }
  pc = 0x120337b5; continue;
 }
 0x120337b5 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1203385cu32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x12033848u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x120337c4 => {
  { let v: u8 = 0xau8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x120337de; continue;
 }
 0x120337c9 => {
  { let v: u8 = 0x27u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x120337de; continue;
 }
 0x120337ce => {
  { let v: u8 = 0x22u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x120337de; continue;
 }
 0x120337d3 => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x120337de; continue;
 }
 0x120337d8 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x120337de; continue;
 }
 0x120337dc => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x120337de; continue;
 }
 0x120337de => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.cf { pc = 0x12033803; continue; }
  pc = 0x120337ed; continue;
 }
 0x120337ed => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1204ab60u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12033800); f_12022640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12033803; continue;
 }
 0x12033803 => {
  { let v: u32 = 0x11cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x12033826; continue; }
  pc = 0x1203380d; continue;
 }
 0x1203380d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1204ab38u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12033823); f_12022640(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12033826; continue;
 }
 0x12033826 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x22u8); }
  if !cpu.zf { pc = 0x12033771; continue; }
  pc = 0x12033832; continue;
 }
 0x12033832 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033848(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033848); }
 let mut pc: u32 = 0x12033848;
 loop { match pc {
 0x12033848 => {
  cpu.unimplemented(0x12033848, "Into");
  cpu.unimplemented(0x12033849, "Aaa");
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.unimplemented(0x1203384d, "Aaa");
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), (cpu.ecx & 0xff)); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  cpu.unimplemented(0x12033854, "Les");
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v = cpu.st(0) / cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x4u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  {  }
  {  }
  f_120338b0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120338b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120338b0); }
 let mut pc: u32 = 0x120338b0;
 loop { match pc {
 0x120338b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  cpu.push(0x120338bb); f_120333c0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x120u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x120338cc); f_12033420(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x124u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x12033906; continue; }
  pc = 0x120338e9; continue;
 }
 0x120338e9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x120338f3); f_12033f10(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x12033906 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203391f; continue; }
  pc = 0x1203390c; continue;
 }
 0x1203390c => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x12033987; continue;
 }
 0x1203391f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x120339b4; continue; }
  pc = 0x12033927; continue;
 }
 0x12033927 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1203392e); f_12033e80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x12033974; continue; }
  pc = 0x12033936; continue;
 }
 0x12033936 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12033974; continue; }
  pc = 0x1203393f; continue;
 }
 0x1203393f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1203395b; continue; }
  pc = 0x1203394b; continue;
 }
 0x1203394b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1203394b; continue; }
  pc = 0x1203395b; continue;
 }
 0x1203395b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x12033974 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x12033987; continue;
 }
 0x12033987 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1203398e); f_12033f10(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x120339b4; continue;
 }
 0x120339b4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120339c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120339c0); }
 let mut pc: u32 = 0x120339c0;
 loop { match pc {
 0x120339c0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  cpu.push(0x120339cc); f_120333c0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x121a3a58u32); cpu.push(0x120339de); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.ebp, 0xffffffffu32); }
  if !cpu.zf { pc = 0x120339fc; continue; }
  pc = 0x120339e8; continue;
 }
 0x120339e8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1204ac20u32; cpu.push(v); }
  { let v = 0x1204ac14u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x120339f9); f_1202bbb0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x120339fc; continue;
 }
 0x120339fc => {
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x121a3a30u32); cpu.push(0x12033a03); cpu.call(t);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x120u32.wrapping_add(cpu.ebx), v); }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x121a3a5cu32); cpu.push(0x12033a2a); cpu.call(t);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x12033a41); f_120338b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x11cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033a50); }
 let mut pc: u32 = 0x12033a50;
 loop { match pc {
 0x12033a50 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12033a74; continue; }
  pc = 0x12033a5e; continue;
 }
 0x12033a5e => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12033a67); f_12034d58(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x12033a5e; continue; }
  pc = 0x12033a74; continue;
 }
 0x12033a74 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033a80); }
 let mut pc: u32 = 0x12033a80;
 loop { match pc {
 0x12033a80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12033aa4; continue; }
  pc = 0x12033a8e; continue;
 }
 0x12033a8e => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12033a97); f_120354cb(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x12033a8e; continue; }
  pc = 0x12033aa4; continue;
 }
 0x12033aa4 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033ab0); }
 let mut pc: u32 = 0x12033ab0;
 loop { match pc {
 0x12033ab0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x12033b05; continue; }
  pc = 0x12033ace; continue;
 }
 0x12033ace => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x12033af2; continue; }
  pc = 0x12033ad2; continue;
 }
 0x12033ad2 => {
  { cpu.sub32(cpu.eax, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x12033adf; continue; }
  pc = 0x12033ad7; continue;
 }
 0x12033ad7 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12033adf; continue; }
  pc = 0x12033adc; continue;
 }
 0x12033adc => {
  { let v: u32 = cpu.eax.wrapping_sub(0x20u32); cpu.eax = v; }
  pc = 0x12033adf; continue;
 }
 0x12033adf => {
  { cpu.sub32(cpu.ecx, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x12033aec; continue; }
  pc = 0x12033ae4; continue;
 }
 0x12033ae4 => {
  { cpu.sub32(cpu.ecx, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12033aec; continue; }
  pc = 0x12033ae9; continue;
 }
 0x12033ae9 => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x20u32); cpu.ecx = v; }
  pc = 0x12033aec; continue;
 }
 0x12033aec => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x12033b0b; continue; }
  pc = 0x12033af0; continue;
 }
 0x12033af0 => {
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12033b12; continue; }
  pc = 0x12033af2; continue;
 }
 0x12033af2 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12033b05; continue; }
  pc = 0x12033af6; continue;
 }
 0x12033af6 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x12033ace; continue; }
  pc = 0x12033b05; continue;
 }
 0x12033b05 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033b0b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033b12 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033b20); }
 let mut pc: u32 = 0x12033b20;
 loop { match pc {
 0x12033b20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x12033b29; continue;
 }
 0x12033b29 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x12033b55; continue; }
  pc = 0x12033b35; continue;
 }
 0x12033b35 => {
  { cpu.sub32(cpu.eax, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x12033b42; continue; }
  pc = 0x12033b3a; continue;
 }
 0x12033b3a => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12033b42; continue; }
  pc = 0x12033b3f; continue;
 }
 0x12033b3f => {
  { let v: u32 = cpu.eax.wrapping_sub(0x20u32); cpu.eax = v; }
  pc = 0x12033b42; continue;
 }
 0x12033b42 => {
  { cpu.sub32(cpu.ecx, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x12033b4f; continue; }
  pc = 0x12033b47; continue;
 }
 0x12033b47 => {
  { cpu.sub32(cpu.ecx, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12033b4f; continue; }
  pc = 0x12033b4c; continue;
 }
 0x12033b4c => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x20u32); cpu.ecx = v; }
  pc = 0x12033b4f; continue;
 }
 0x12033b4f => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x12033b5b; continue; }
  pc = 0x12033b53; continue;
 }
 0x12033b53 => {
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12033b60; continue; }
  pc = 0x12033b55; continue;
 }
 0x12033b55 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12033b67; continue; }
  pc = 0x12033b59; continue;
 }
 0x12033b59 => {
  pc = 0x12033b29; continue;
 }
 0x12033b5b => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033b60 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033b67 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033b70); }
 let mut pc: u32 = 0x12033b70;
 loop { match pc {
 0x12033b70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x12033ba7; continue; }
  pc = 0x12033b8e; continue;
 }
 0x12033b8e => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x12033bad; continue; }
  pc = 0x12033b92; continue;
 }
 0x12033b92 => {
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12033bb4; continue; }
  pc = 0x12033b94; continue;
 }
 0x12033b94 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12033ba7; continue; }
  pc = 0x12033b98; continue;
 }
 0x12033b98 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x12033b8e; continue; }
  pc = 0x12033ba7; continue;
 }
 0x12033ba7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033bad => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033bb4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033bc0); }
 let mut pc: u32 = 0x12033bc0;
 loop { match pc {
 0x12033bc0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x12033be7; continue; }
  pc = 0x12033bd5; continue;
 }
 0x12033bd5 => {
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12033bec; continue; }
  pc = 0x12033bd7; continue;
 }
 0x12033bd7 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12033bf3; continue; }
  pc = 0x12033bdb; continue;
 }
 0x12033bdb => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x12033bd5; continue; }
  pc = 0x12033be7; continue;
 }
 0x12033be7 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033bec => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033bf3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033c00); }
 let mut pc: u32 = 0x12033c00;
 loop { match pc {
 0x12033c00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebp)), 0x2du8); }
  if !cpu.zf { pc = 0x12033c0f; continue; }
  pc = 0x12033c0e; continue;
 }
 0x12033c0e => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  pc = 0x12033c0f; continue;
 }
 0x12033c0f => {
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8) ^ (cpu.ebx as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12033c47; continue; }
  pc = 0x12033c25; continue;
 }
 0x12033c25 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebp.wrapping_mul(1))) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12033c2f); f_12034d08(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12033c42; continue; }
  pc = 0x12033c36; continue;
 }
 0x12033c36 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebp.wrapping_mul(1))), 0x2eu8); }
  if !cpu.zf { pc = 0x12033c4e; continue; }
  pc = 0x12033c3c; continue;
 }
 0x12033c3c => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x12033c4e; continue; }
  pc = 0x12033c40; continue;
 }
 0x12033c40 => {
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x12033c42; continue;
 }
 0x12033c42 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x12033c25; continue; }
  pc = 0x12033c47; continue;
 }
 0x12033c47 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12033c4e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033c60); }
 let mut pc: u32 = 0x12033c60;
 loop { match pc {
 0x12033c60 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x1204994cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12033c7f); f_1203471e(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x12033cf3; continue; }
  pc = 0x12033c8a; continue;
 }
 0x12033c8a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12033c98; continue; }
  pc = 0x12033c93; continue;
 }
 0x12033c93 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x12033c9a; continue;
 }
 0x12033c98 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x12033c9a; continue;
 }
 0x12033c9a => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12033cb7); f_12033f10(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x12033cf3 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033d00); }
 let mut pc: u32 = 0x12033d00;
 loop { match pc {
 0x12033d00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x12044424u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12033d1a); f_1203471e(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x12033d8e; continue; }
  pc = 0x12033d25; continue;
 }
 0x12033d25 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12033d33; continue; }
  pc = 0x12033d2e; continue;
 }
 0x12033d2e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x12033d35; continue;
 }
 0x12033d33 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x12033d35; continue;
 }
 0x12033d35 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12033d52); f_12033f10(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x12033d8e => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033da0); }
 let mut pc: u32 = 0x12033da0;
 loop { match pc {
 0x12033da0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x12044434u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12033dba); f_1203471e(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x12033e2e; continue; }
  pc = 0x12033dc5; continue;
 }
 0x12033dc5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12033dd3; continue; }
  pc = 0x12033dce; continue;
 }
 0x12033dce => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x12033dd5; continue;
 }
 0x12033dd3 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x12033dd5; continue;
 }
 0x12033dd5 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12033df2); f_12033f10(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x12033e2e => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033e40); }
 let mut pc: u32 = 0x12033e40;
 loop { match pc {
 0x12033e40 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12033e4f; continue; }
  pc = 0x12033e4a; continue;
 }
 0x12033e4a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x12033e51; continue;
 }
 0x12033e4f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x12033e51; continue;
 }
 0x12033e51 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12033e6d; continue; }
  pc = 0x12033e59; continue;
 }
 0x12033e59 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x12033e60); f_12033e80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x12033e6d; continue;
 }
 0x12033e6d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033e80); }
 let mut pc: u32 = 0x12033e80;
 loop { match pc {
 0x12033e80 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if cpu.zf { pc = 0x12033f02; continue; }
  pc = 0x12033e8e; continue;
 }
 0x12033e8e => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v = cpu.ebp; cpu.push(v); }
  if cpu.zf { pc = 0x12033e98; continue; }
  pc = 0x12033e93; continue;
 }
 0x12033e93 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  pc = 0x12033e9a; continue;
 }
 0x12033e98 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x12033e9a; continue;
 }
 0x12033e9a => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x12033ea1); f_120346ee(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x12033eb5; continue; }
  pc = 0x12033ea8; continue;
 }
 0x12033ea8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x12033eb7; continue;
 }
 0x12033eb5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x12033eb7; continue;
 }
 0x12033eb7 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x12033ec6); f_12033f10(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12033ed4); f_12034930(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x12033f02; continue; }
  pc = 0x12033ee6; continue;
 }
 0x12033ee6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12033f02; continue; }
  pc = 0x12033eea; continue;
 }
 0x12033eea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12033ef9; continue; }
  pc = 0x12033ef0; continue;
 }
 0x12033ef0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12033ef6); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12033ef9; continue;
 }
 0x12033ef9 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12033eff); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x12033f02; continue;
 }
 0x12033f02 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033f10); }
 let mut pc: u32 = 0x12033f10;
 loop { match pc {
 0x12033f10 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x12033f3f; continue; }
  pc = 0x12033f1f; continue;
 }
 0x12033f1f => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x12033f26); f_120346ee(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x12033f3a; continue; }
  pc = 0x12033f2d; continue;
 }
 0x12033f2d => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x12033f3c; continue;
 }
 0x12033f3a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x12033f3c; continue;
 }
 0x12033f3c => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12033f3f; continue;
 }
 0x12033f3f => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x12033f46); f_12033e80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = (!cpu.zf) as u8; cpu.w8(0xfu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x12033fd8; continue; }
  pc = 0x12033f5b; continue;
 }
 0x12033f5b => {
  { cpu.sub32(cpu.ecx, 0x1u32); }
  { let v = cpu.ebx; cpu.push(v); }
  if !cpu.zf { pc = 0x12033f66; continue; }
  pc = 0x12033f61; continue;
 }
 0x12033f61 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x12033f7b; continue;
 }
 0x12033f66 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = 0x14u32; cpu.ebx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { cpu.sub32(cpu.edx, cpu.edi); }
  if cpu.zf { pc = 0x12033f78; continue; }
  pc = 0x12033f74; continue;
 }
 0x12033f74 => {
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebx); cpu.ecx = v; }
  pc = 0x12033f78; continue;
 }
 0x12033f78 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x12033f7b; continue;
 }
 0x12033f7b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12033f87); f_120346ee(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x17u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12033fc0; continue; }
  pc = 0x12033f94; continue;
 }
 0x12033f94 => {
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12033fc0; continue; }
  pc = 0x12033f9c; continue;
 }
 0x12033f9c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x12033fc0; continue;
 }
 0x12033fc0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x12033fd2; continue; }
  pc = 0x12033fc9; continue;
 }
 0x12033fc9 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12033fcf); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x12033fd2; continue;
 }
 0x12033fd2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x12033fd8; continue;
 }
 0x12033fd8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12033fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12033fe0); }
 let mut pc: u32 = 0x12033fe0;
 loop { match pc {
 0x12033fe0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x12033fe8); f_12033e80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12034007; continue; }
  pc = 0x12033ff3; continue;
 }
 0x12033ff3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5cu8); }
  if !cpu.zf { pc = 0x12033fff; continue; }
  pc = 0x12033ffc; continue;
 }
 0x12033ffc => {
  { let v: u8 = 0x2fu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12033fff; continue;
 }
 0x12033fff => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf != cpu.of) { pc = 0x12033ff3; continue; }
  pc = 0x12034007; continue;
 }
 0x12034007 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034010); }
 let mut pc: u32 = 0x12034010;
 loop { match pc {
 0x12034010 => {
  { let v: u32 = 0x10000u32; cpu.eax = v; }
  cpu.push(0x1203401a); f_12034880(cpu);
  { let v: u32 = cpu.r32(0x1000cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x10010u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12034034); f_12034b92(cpu);
  { let v: u32 = cpu.r32(0x10014u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10010u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1203404f); f_12034930(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10018u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034060); }
 let mut pc: u32 = 0x12034060;
 loop { match pc {
 0x12034060 => {
  cpu.push(0x12034065); f_12034078(cpu);
  cpu.push(0x1203406a); f_120358d3(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1219e6fcu32, v); }
  cpu.push(0x12034074); f_12035883(cpu);
  {  }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034077(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034077); }
 let mut pc: u32 = 0x12034077;
 loop { match pc {
 0x12034077 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034078(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034078); }
 let mut pc: u32 = 0x12034078;
 loop { match pc {
 0x12034078 => {
  { let v: u32 = 0x12035cacu32; cpu.eax = v; }
  { let v: u32 = 0x12035956u32; cpu.w32(0x1204acb0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1204acacu32, v); }
  { let v: u32 = 0x120359bcu32; cpu.w32(0x1204acb4u32, v); }
  { let v: u32 = 0x120358fcu32; cpu.w32(0x1204acb8u32, v); }
  { let v: u32 = 0x120359a4u32; cpu.w32(0x1204acbcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1204acc0u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120340b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120340b0); }
 let mut pc: u32 = 0x120340b0;
 loop { match pc {
 0x120340b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u16 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), 0xcu8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); }
  { let v = cpu.fi64(cpu.st(0)); cpu.w64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.fpu_control = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120340d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120340d7); }
 let mut pc: u32 = 0x120340d7;
 loop { match pc {
 0x120340d7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  pc = cpu.eax; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203410b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203410b); }
 let mut pc: u32 = 0x1203410b;
 loop { match pc {
 0x1203410b => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let a = cpu.r32(0x0u32.wrapping_add(cpu.esp)); let b = cpu.eax; { let v: u32 = b; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); } { let v: u32 = a; cpu.eax = v; } }
  pc = cpu.eax; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034112(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034112); }
 let mut pc: u32 = 0x12034112;
 loop { match pc {
 0x12034112 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let a = cpu.r32(0x0u32.wrapping_add(cpu.esp)); let b = cpu.eax; { let v: u32 = b; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); } { let v: u32 = a; cpu.eax = v; } }
  pc = cpu.eax; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034119(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034119); }
 let mut pc: u32 = 0x12034119;
 loop { match pc {
 0x12034119 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x12034141u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12034141); f_1203f4a0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0xfdu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203419e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203419e); }
 let mut pc: u32 = 0x1203419e;
 loop { match pc {
 0x1203419e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x120341f2u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x120341e3); f_12036530(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120341f2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120341f2); }
 let mut pc: u32 = 0x120341f2;
 loop { match pc {
 0x120341f2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12034212); f_12035d22(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034217(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034217); }
 let mut pc: u32 = 0x12034217;
 loop { match pc {
 0x12034217 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x34u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x120342cdu32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1203429fu32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x12034296); f_12036601(cpu);
  let t = cpu.r32(0x68u32.wrapping_add(cpu.eax)); cpu.push(0x12034299); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x120342bc; continue; }
  pc = 0x120342a5; continue;
 }
 0x120342a5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x120342c5; continue;
 }
 0x120342bc => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x120342c5; continue;
 }
 0x120342c5 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120342cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120342cd); }
 let mut pc: u32 = 0x120342cd;
 loop { match pc {
 0x120342cd => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x66u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120342f0; continue; }
  pc = 0x120342e1; continue;
 }
 0x120342e1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203433d; continue;
 }
 0x120342f0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12034317); f_12035d22(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x1203432e; continue; }
  pc = 0x12034323; continue;
 }
 0x12034323 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203432e); f_12034119(cpu);
  pc = 0x1203432e; continue;
 }
 0x1203432e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  pc = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); continue;
 }
 0x1203433d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034342(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034342); }
 let mut pc: u32 = 0x12034342;
 loop { match pc {
 0x12034342 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x12034399; continue; }
  pc = 0x12034360; continue;
 }
 0x12034360 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1203436a; continue; }
  pc = 0x12034365; continue;
 }
 0x12034365 => {
  cpu.push(0x1203436a); f_12036769(cpu);
  pc = 0x1203436a; continue;
 }
 0x1203436a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))), cpu.ecx); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  if (cpu.sf == cpu.of) { pc = 0x1203437f; continue; }
  pc = 0x1203437a; continue;
 }
 0x1203437a => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.eax))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12034384; continue; }
  pc = 0x1203437f; continue;
 }
 0x1203437f => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x12034390; continue; }
  pc = 0x12034384; continue;
 }
 0x12034384 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12034390; continue;
 }
 0x12034390 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x12034360; continue; }
  pc = 0x12034396; continue;
 }
 0x12034396 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x12034399; continue;
 }
 0x12034399 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.edi))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x120343ad; continue; }
  pc = 0x120343a9; continue;
 }
 0x120343a9 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x120343b2; continue; }
  pc = 0x120343ad; continue;
 }
 0x120343ad => {
  cpu.push(0x120343b2); f_12036769(cpu);
  pc = 0x120343b2; continue;
 }
 0x120343b2 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120343c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120343c0); }
 let mut pc: u32 = 0x120343c0;
 loop { match pc {
 0x120343c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x120343d8u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x120343d8); f_1203f4a0(cpu);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120343e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120343e0); }
 let mut pc: u32 = 0x120343e0;
 loop { match pc {
 0x120343e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x6u32); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x12034401; continue; }
  pc = 0x120343f2; continue;
 }
 0x120343f2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  pc = 0x12034401; continue;
 }
 0x12034401 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034402(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034402); }
 let mut pc: u32 = 0x12034402;
 loop { match pc {
 0x12034402 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffffeu32; cpu.push(v); }
  { let v = 0x120343e0u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x1203441f; continue;
 }
 0x1203441f => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1203445c; continue; }
  pc = 0x1203442e; continue;
 }
 0x1203442e => {
  { cpu.sub32(cpu.esi, cpu.r32(0x24u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x1203445c; continue; }
  pc = 0x12034434; continue;
 }
 0x12034434 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))), 0x0u32); }
  if !cpu.zf { pc = 0x1203445a; continue; }
  pc = 0x12034448; continue;
 }
 0x12034448 => {
  { let v = 0x101u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x12034456); f_12034496(cpu);
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(0x1203445a); cpu.call(t);
  pc = 0x1203445a; continue;
 }
 0x1203445a => {
  pc = 0x1203441f; continue;
 }
 0x1203445c => {
  { let v: u32 = cpu.pop(); cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203446a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203446a); }
 let mut pc: u32 = 0x1203446a;
 loop { match pc {
 0x1203446a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x120343e0u32); }
  if !cpu.zf { pc = 0x1203448c; continue; }
  pc = 0x1203447c; continue;
 }
 0x1203447c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ecx)), cpu.edx); }
  if !cpu.zf { pc = 0x1203448c; continue; }
  pc = 0x12034487; continue;
 }
 0x12034487 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1203448c; continue;
 }
 0x1203448c => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203448d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203448d); }
 let mut pc: u32 = 0x1203448d;
 loop { match pc {
 0x1203448d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1204ac48u32; cpu.ebx = v; }
  pc = 0x120344a0; continue;
 }
 0x120344a0 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034496(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034496); }
 let mut pc: u32 = 0x12034496;
 loop { match pc {
 0x12034496 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1204ac48u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120344ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120344ae); }
 let mut pc: u32 = 0x120344ae;
 loop { match pc {
 0x120344ae => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x120344b7); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120344b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120344b9); }
 let mut pc: u32 = 0x120344b9;
 loop { match pc {
 0x120344b9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120414a8u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120344e7; continue;
 }
 0x120344e7 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if (cpu.sf == cpu.of) { pc = 0x12034502; continue; }
  pc = 0x120344ef; continue;
 }
 0x120344ef => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x120344f7); cpu.call(t);
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120344e7; continue;
 }
 0x12034502 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12034512); f_12034523(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034523(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034523); }
 let mut pc: u32 = 0x12034523;
 loop { match pc {
 0x12034523 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1203453a; continue; }
  pc = 0x12034529; continue;
 }
 0x12034529 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203453a); f_1203467a(cpu);
  pc = 0x1203453a; continue;
 }
 0x1203453a => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203453b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203453b); }
 let mut pc: u32 = 0x1203453b;
 loop { match pc {
 0x1203453b => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12034541); f_12036992(cpu);
  { let v = cpu.r32(0x12351b30u32); cpu.push(v); }
  cpu.push(0x1203454c); f_12036af6(cpu);
  { let v: u32 = cpu.r32(0x12351b30u32); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12351b2cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x120345a1; continue; }
  pc = 0x12034564; continue;
 }
 0x12034564 => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1203456a); f_12036af6(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x12351b30u32); cpu.push(v); }
  cpu.push(0x12034579); f_120369be(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12034584; continue; }
  pc = 0x12034580; continue;
 }
 0x12034580 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x120345b0; continue;
 }
 0x12034584 => {
  { let v: u32 = cpu.r32(0x12351b2cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0x12351b30u32)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12351b30u32, v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12351b2cu32, v); }
  pc = 0x120345a1; continue;
 }
 0x120345a1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x12351b2cu32), 0x4u32); cpu.w32(0x12351b2cu32, v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x120345b0; continue;
 }
 0x120345b0 => {
  cpu.push(0x120345b5); f_1203699b(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120345b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120345b9); }
 let mut pc: u32 = 0x120345b9;
 loop { match pc {
 0x120345b9 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x120345c2); f_1203453b(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120345cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120345cb); }
 let mut pc: u32 = 0x120345cb;
 loop { match pc {
 0x120345cb => {
  { let v = 0x80u32; cpu.push(v); }
  cpu.push(0x120345d5); f_12035606(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12351b30u32, v); }
  if !cpu.zf { pc = 0x120345ec; continue; }
  pc = 0x120345df; continue;
 }
 0x120345df => {
  { let v = 0x18u32; cpu.push(v); }
  cpu.push(0x120345e6); f_12035850(cpu);
  { let v: u32 = cpu.r32(0x12351b30u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120345ec; continue;
 }
 0x120345ec => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x12351b30u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12351b2cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120345fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120345fa); }
 let mut pc: u32 = 0x120345fa;
 loop { match pc {
 0x120345fa => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120414b8u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12034631; continue;
 }
 0x12034631 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x12034641; continue; }
  pc = 0x12034636; continue;
 }
 0x12034636 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.esi); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x1203463f); cpu.call(t);
  pc = 0x12034631; continue;
 }
 0x12034641 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12034651); f_12034662(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034662(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034662); }
 let mut pc: u32 = 0x12034662;
 loop { match pc {
 0x12034662 => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12034679; continue; }
  pc = 0x12034668; continue;
 }
 0x12034668 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12034679); f_1203467a(cpu);
  pc = 0x12034679; continue;
 }
 0x12034679 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203467a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203467a); }
 let mut pc: u32 = 0x1203467a;
 loop { match pc {
 0x1203467a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120414c8u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120346a3; continue;
 }
 0x120346a3 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x120346c3; continue; }
  pc = 0x120346a8; continue;
 }
 0x120346a8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x120346b4); cpu.call(t);
  pc = 0x120346a3; continue;
 }
 0x120346c3 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120346b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120346b6); }
 let mut pc: u32 = 0x120346b6;
 loop { match pc {
 0x120346b6 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x120346be); f_120346d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120346c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120346c0); }
 let mut pc: u32 = 0x120346c0;
 loop { match pc {
 0x120346c0 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120346d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120346d8); }
 let mut pc: u32 = 0x120346d8;
 loop { match pc {
 0x120346d8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if cpu.zf { pc = 0x120346e9; continue; }
  pc = 0x120346e6; continue;
 }
 0x120346e6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120346e9 => {
  pc = 0x12036708; continue;
 }
 0x12036708 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041588u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036737); f_12036601(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1203675b; continue; }
  pc = 0x1203673c; continue;
 }
 0x1203673c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036748); f_12036601(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1203674b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203675b; continue;
 }
 0x1203675b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036764); f_12036764(cpu);
  f_12036764(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120346ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120346ee); }
 let mut pc: u32 = 0x120346ee;
 loop { match pc {
 0x120346ee => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x120346f9); f_12035618(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120346fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120346fc); }
 let mut pc: u32 = 0x120346fc;
 loop { match pc {
 0x120346fc => {
  cpu.push(0x12034701); f_12036601(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x343fdu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x269ec3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203471e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203471e); }
 let mut pc: u32 = 0x1203471e;
 loop { match pc {
 0x1203471e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x42u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x7fffffffu32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203474c); f_12036c53(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.sf { pc = 0x1203475e; continue; }
  pc = 0x12034756; continue;
 }
 0x12034756 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203476b; continue;
 }
 0x1203475e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x12034769); f_12036b3b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203476b; continue;
 }
 0x1203476b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034770); }
 let mut pc: u32 = 0x12034770;
 loop { match pc {
 0x12034770 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x49u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1203478c); f_12037f10(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203479f); f_1203745d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120347a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120347a4); }
 let mut pc: u32 = 0x120347a4;
 loop { match pc {
 0x120347a4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x120347ae; continue;
 }
 0x120347ae => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120347c6; continue; }
  pc = 0x120347b7; continue;
 }
 0x120347b7 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120347c2); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120347d5; continue;
 }
 0x120347c6 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x120347d5; continue;
 }
 0x120347d5 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120347dc; continue; }
  pc = 0x120347d9; continue;
 }
 0x120347d9 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x120347ae; continue;
 }
 0x120347dc => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120347e6); f_12037f10(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120347f2); f_12037f8b(cpu);
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034800); }
 let mut pc: u32 = 0x12034800;
 loop { match pc {
 0x12034800 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203487a; continue; }
  pc = 0x12034811; continue;
 }
 0x12034811 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x12034867; continue; }
  pc = 0x12034818; continue;
 }
 0x12034818 => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203483a; continue; }
  pc = 0x12034825; continue;
 }
 0x12034825 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12034834; continue; }
  pc = 0x12034829; continue;
 }
 0x12034829 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1203482c; continue;
 }
 0x1203482c => {
  { cpu.sub8((cpu.eax as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203483a; continue; }
  pc = 0x12034830; continue;
 }
 0x12034830 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x12034829; continue; }
  pc = 0x12034834; continue;
 }
 0x12034834 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203483a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), ((cpu.edx >> 8) as u8)); }
  if !cpu.zf { pc = 0x1203482c; continue; }
  pc = 0x12034841; continue;
 }
 0x12034841 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x12034844; continue;
 }
 0x12034844 => {
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x12034873; continue; }
  pc = 0x1203484b; continue;
 }
 0x1203484b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), ((cpu.eax >> 8) as u8)); }
  if !cpu.zf { pc = 0x12034818; continue; }
  pc = 0x12034854; continue;
 }
 0x12034854 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12034873; continue; }
  pc = 0x1203485b; continue;
 }
 0x1203485b => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  { cpu.sub8((cpu.eax as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x12034844; continue; }
  pc = 0x12034865; continue;
 }
 0x12034865 => {
  pc = 0x12034818; continue;
 }
 0x12034867 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x12034a46; continue;
 }
 0x12034873 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203487a => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034a30 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034a46 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, 0x3u32); }
  if cpu.zf { pc = 0x12034a6b; continue; }
  pc = 0x12034a58; continue;
 }
 0x12034a58 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12034a30; continue; }
  pc = 0x12034a5f; continue;
 }
 0x12034a5f => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x12034ab4; continue; }
  pc = 0x12034a63; continue;
 }
 0x12034a63 => {
  { cpu.and32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x12034a58; continue; }
  pc = 0x12034a6b; continue;
 }
 0x12034a6b => {
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  pc = 0x12034a76; continue;
 }
 0x12034a76 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x81010100u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12034ab8; continue; }
  pc = 0x12034a9c; continue;
 }
 0x12034a9c => {
  { let v: u32 = cpu.and32(cpu.eax, 0x81010100u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12034a76; continue; }
  pc = 0x12034aa3; continue;
 }
 0x12034aa3 => {
  { let v: u32 = cpu.and32(cpu.eax, 0x1010100u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x12034ab2; continue; }
  pc = 0x12034aaa; continue;
 }
 0x12034aaa => {
  { let v: u32 = cpu.and32(cpu.esi, 0x80000000u32); cpu.esi = v; }
  if !cpu.zf { pc = 0x12034a76; continue; }
  pc = 0x12034ab2; continue;
 }
 0x12034ab2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x12034ab4; continue;
 }
 0x12034ab4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034ab8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12034af5; continue; }
  pc = 0x12034abf; continue;
 }
 0x12034abf => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12034ab2; continue; }
  pc = 0x12034ac3; continue;
 }
 0x12034ac3 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12034aee; continue; }
  pc = 0x12034ac7; continue;
 }
 0x12034ac7 => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x12034ab2; continue; }
  pc = 0x12034acb; continue;
 }
 0x12034acb => {
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12034ae7; continue; }
  pc = 0x12034ad2; continue;
 }
 0x12034ad2 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12034ab2; continue; }
  pc = 0x12034ad6; continue;
 }
 0x12034ad6 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12034ae0; continue; }
  pc = 0x12034ada; continue;
 }
 0x12034ada => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x12034ab2; continue; }
  pc = 0x12034ade; continue;
 }
 0x12034ade => {
  pc = 0x12034a76; continue;
 }
 0x12034ae0 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034ae7 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034aee => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034af5 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034880); }
 let mut pc: u32 = 0x12034880;
 loop { match pc {
 0x12034880 => {
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x1000u32); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  if cpu.cf { pc = 0x120348a0; continue; }
  pc = 0x1203488c; continue;
 }
 0x1203488c => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x1000u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x1000u32); cpu.eax = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { cpu.sub32(cpu.eax, 0x1000u32); }
  if !cpu.cf { pc = 0x1203488c; continue; }
  pc = 0x120348a0; continue;
 }
 0x120348a0 => {
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120348af(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120348af); }
 let mut pc: u32 = 0x120348af;
 loop { match pc {
 0x120348af => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1bu32; cpu.push(v); }
  { let v: u32 = 0x120414d8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x120348bf); f_12038114(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120348ce; continue; }
  pc = 0x120348c7; continue;
 }
 0x120348c7 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120348cd); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120348ce; continue;
 }
 0x120348ce => {
  { let v = 0x1bu32; cpu.push(v); }
  cpu.push(0x120348d5); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120348d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120348d8); }
 let mut pc: u32 = 0x120348d8;
 loop { match pc {
 0x120348d8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x120348e0); f_120348af(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x120348ee; continue; }
  pc = 0x120348e7; continue;
 }
 0x120348e7 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120348ed); f_120344ae(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120348ee; continue;
 }
 0x120348ee => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120348f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120348f4); }
 let mut pc: u32 = 0x120348f4;
 loop { match pc {
 0x120348f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x120414e0u32; cpu.esi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041004u32); cpu.push(0x12034928); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034930); }
 let mut pc: u32 = 0x12034930;
 loop { match pc {
 0x12034930 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x120349b3; continue; }
  pc = 0x12034939; continue;
 }
 0x12034939 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, 0x3u32); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  if !cpu.zf { pc = 0x12034954; continue; }
  pc = 0x1203494d; continue;
 }
 0x1203494d => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120349c1; continue; }
  pc = 0x12034952; continue;
 }
 0x12034952 => {
  pc = 0x12034975; continue;
 }
 0x12034954 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x12034982; continue; }
  pc = 0x1203495d; continue;
 }
 0x1203495d => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1203498a; continue; }
  pc = 0x12034961; continue;
 }
 0x12034961 => {
  { cpu.and32(cpu.esi, 0x3u32); }
  if !cpu.zf { pc = 0x12034954; continue; }
  pc = 0x12034969; continue;
 }
 0x12034969 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120349c1; continue; }
  pc = 0x12034970; continue;
 }
 0x12034970 => {
  { let v: u32 = cpu.and32(cpu.ebx, 0x3u32); cpu.ebx = v; }
  if cpu.zf { pc = 0x12034982; continue; }
  pc = 0x12034975; continue;
 }
 0x12034975 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x120349ae; continue; }
  pc = 0x1203497f; continue;
 }
 0x1203497f => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x12034975; continue; }
  pc = 0x12034982; continue;
 }
 0x12034982 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203498a => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if cpu.zf { pc = 0x120349a4; continue; }
  pc = 0x12034992; continue;
 }
 0x12034992 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x12034a26; continue; }
  pc = 0x1203499c; continue;
 }
 0x1203499c => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x12034992; continue; }
  pc = 0x120349a4; continue;
 }
 0x120349a4 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12034a17; continue; }
  pc = 0x120349ab; continue;
 }
 0x120349ab => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x120349ae; continue;
 }
 0x120349ae => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x120349ab; continue; }
  pc = 0x120349b1; continue;
 }
 0x120349b1 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x120349b3; continue;
 }
 0x120349b3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120349b9 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x12034970; continue; }
  pc = 0x120349c1; continue;
 }
 0x120349c1 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x120349b9; continue; }
  pc = 0x120349db; continue;
 }
 0x120349db => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x12034a0b; continue; }
  pc = 0x120349df; continue;
 }
 0x120349df => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x12034a01; continue; }
  pc = 0x120349e3; continue;
 }
 0x120349e3 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x120349f7; continue; }
  pc = 0x120349eb; continue;
 }
 0x120349eb => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if !cpu.zf { pc = 0x120349b9; continue; }
  pc = 0x120349f3; continue;
 }
 0x120349f3 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x12034a0f; continue;
 }
 0x120349f7 => {
  { let v: u32 = cpu.edx & 0xffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x12034a0f; continue;
 }
 0x12034a01 => {
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x12034a0f; continue;
 }
 0x12034a0b => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x12034a0f; continue;
 }
 0x12034a0f => {
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x12034a21; continue; }
  pc = 0x12034a17; continue;
 }
 0x12034a17 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x12034a19; continue;
 }
 0x12034a19 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12034a19; continue; }
  pc = 0x12034a21; continue;
 }
 0x12034a21 => {
  { let v: u32 = cpu.and32(cpu.ebx, 0x3u32); cpu.ebx = v; }
  if !cpu.zf { pc = 0x120349ab; continue; }
  pc = 0x12034a26; continue;
 }
 0x12034a26 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034a40); }
 let mut pc: u32 = 0x12034a40;
 loop { match pc {
 0x12034a30 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034a40 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, 0x3u32); }
  if cpu.zf { pc = 0x12034a6b; continue; }
  pc = 0x12034a58; continue;
 }
 0x12034a58 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12034a30; continue; }
  pc = 0x12034a5f; continue;
 }
 0x12034a5f => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x12034ab4; continue; }
  pc = 0x12034a63; continue;
 }
 0x12034a63 => {
  { cpu.and32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x12034a58; continue; }
  pc = 0x12034a6b; continue;
 }
 0x12034a6b => {
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx | cpu.eax; cpu.ebx = v; }
  pc = 0x12034a76; continue;
 }
 0x12034a76 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x81010100u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12034ab8; continue; }
  pc = 0x12034a9c; continue;
 }
 0x12034a9c => {
  { let v: u32 = cpu.and32(cpu.eax, 0x81010100u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12034a76; continue; }
  pc = 0x12034aa3; continue;
 }
 0x12034aa3 => {
  { let v: u32 = cpu.and32(cpu.eax, 0x1010100u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x12034ab2; continue; }
  pc = 0x12034aaa; continue;
 }
 0x12034aaa => {
  { let v: u32 = cpu.and32(cpu.esi, 0x80000000u32); cpu.esi = v; }
  if !cpu.zf { pc = 0x12034a76; continue; }
  pc = 0x12034ab2; continue;
 }
 0x12034ab2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x12034ab4; continue;
 }
 0x12034ab4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034ab8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12034af5; continue; }
  pc = 0x12034abf; continue;
 }
 0x12034abf => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12034ab2; continue; }
  pc = 0x12034ac3; continue;
 }
 0x12034ac3 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12034aee; continue; }
  pc = 0x12034ac7; continue;
 }
 0x12034ac7 => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x12034ab2; continue; }
  pc = 0x12034acb; continue;
 }
 0x12034acb => {
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12034ae7; continue; }
  pc = 0x12034ad2; continue;
 }
 0x12034ad2 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12034ab2; continue; }
  pc = 0x12034ad6; continue;
 }
 0x12034ad6 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12034ae0; continue; }
  pc = 0x12034ada; continue;
 }
 0x12034ada => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x12034ab2; continue; }
  pc = 0x12034ade; continue;
 }
 0x12034ade => {
  pc = 0x12034a76; continue;
 }
 0x12034ae0 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034ae7 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034aee => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034af5 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034afc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034afc); }
 let mut pc: u32 = 0x12034afc;
 loop { match pc {
 0x12034afc => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x12034b04; continue;
 }
 0x12034b04 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12034b1c; continue; }
  pc = 0x12034b0d; continue;
 }
 0x12034b0d => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12034b18); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12034b2b; continue;
 }
 0x12034b1c => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x12034b2b; continue;
 }
 0x12034b2b => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12034b32; continue; }
  pc = 0x12034b2f; continue;
 }
 0x12034b2f => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x12034b04; continue;
 }
 0x12034b32 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0x2du32); }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  if cpu.zf { pc = 0x12034b42; continue; }
  pc = 0x12034b3d; continue;
 }
 0x12034b3d => {
  { cpu.sub32(cpu.esi, 0x2bu32); }
  if !cpu.zf { pc = 0x12034b46; continue; }
  pc = 0x12034b42; continue;
 }
 0x12034b42 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x12034b46; continue;
 }
 0x12034b46 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x12034b48; continue;
 }
 0x12034b48 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12034b5d; continue; }
  pc = 0x12034b51; continue;
 }
 0x12034b51 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12034b59); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12034b68; continue;
 }
 0x12034b5d => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x12034b68; continue;
 }
 0x12034b68 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12034b79; continue; }
  pc = 0x12034b6c; continue;
 }
 0x12034b6c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x12034b48; continue;
 }
 0x12034b79 => {
  { cpu.sub32(cpu.ebp, 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if !cpu.zf { pc = 0x12034b82; continue; }
  pc = 0x12034b80; continue;
 }
 0x12034b80 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x12034b82; continue;
 }
 0x12034b82 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034b87(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034b87); }
 let mut pc: u32 = 0x12034b87;
 loop { match pc {
 0x12034b87 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12034b90); f_12034afc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034b92(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034b92); }
 let mut pc: u32 = 0x12034b92;
 loop { match pc {
 0x12034b92 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x42u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x7fffffffu32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12034bbf); f_12036c53(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.sf { pc = 0x12034bd1; continue; }
  pc = 0x12034bc9; continue;
 }
 0x12034bc9 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12034bde; continue;
 }
 0x12034bd1 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x12034bdc); f_12036b3b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12034bde; continue;
 }
 0x12034bde => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034be3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034be3); }
 let mut pc: u32 = 0x12034be3;
 loop { match pc {
 0x12034be3 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12034bf0); f_12038370(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12034bf6); f_12038414(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12034c07); f_12036c53(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x12034c10); f_120384a1(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12034c16); f_120383c2(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034c1f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034c1f); }
 let mut pc: u32 = 0x12034c1f;
 loop { match pc {
 0x12034c1f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x12034c34; continue; }
  pc = 0x12034c2e; continue;
 }
 0x12034c2e => {
  { let v: u32 = cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x12034c4b; continue;
 }
 0x12034c34 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12034c3a); f_12038370(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12034c40); f_12034c50(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x12034c48); f_120383c2(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x12034c4b; continue;
 }
 0x12034c4b => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034c50); }
 let mut pc: u32 = 0x12034c50;
 loop { match pc {
 0x12034c50 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x83u8); }
  if cpu.zf { pc = 0x12034c93; continue; }
  pc = 0x12034c5f; continue;
 }
 0x12034c5f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12034c65); f_12038604(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x12034c6d); f_120385ab(cpu);
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x12034c75); f_120384cb(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x12034c81; continue; }
  pc = 0x12034c7c; continue;
 }
 0x12034c7c => {
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  pc = 0x12034c93; continue;
 }
 0x12034c81 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12034c93; continue; }
  pc = 0x12034c88; continue;
 }
 0x12034c88 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12034c8e); f_12035692(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12034c93; continue;
 }
 0x12034c93 => {
  { let v: u32 = cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034c9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034c9c); }
 let mut pc: u32 = 0x12034c9c;
 loop { match pc {
 0x12034c9c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12034ca2); f_1203887d(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x12034caa; continue; }
  pc = 0x12034ca8; continue;
 }
 0x12034ca8 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034caa => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12034cbd); f_1203870d(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x12034cc5); f_120383c2(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034ccd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034ccd); }
 let mut pc: u32 = 0x12034ccd;
 loop { match pc {
 0x12034ccd => {
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12034cdc); f_12034c9c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034ce0); }
 let mut pc: u32 = 0x12034ce0;
 loop { match pc {
 0x12034ce0 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12034cf7; continue; }
  pc = 0x12034ce9; continue;
 }
 0x12034ce9 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12034cf4); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034cf7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x1u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034d08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034d08); }
 let mut pc: u32 = 0x12034d08;
 loop { match pc {
 0x12034d08 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12034d1f; continue; }
  pc = 0x12034d11; continue;
 }
 0x12034d11 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12034d1c); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034d1f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x4u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034d30); }
 let mut pc: u32 = 0x12034d30;
 loop { match pc {
 0x12034d30 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12034d47; continue; }
  pc = 0x12034d39; continue;
 }
 0x12034d39 => {
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12034d44); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034d47 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x8u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034d58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034d58); }
 let mut pc: u32 = 0x12034d58;
 loop { match pc {
 0x12034d58 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x1219e7dcu32), cpu.ebx); }
  if !cpu.zf { pc = 0x12034d76; continue; }
  pc = 0x12034d63; continue;
 }
 0x12034d63 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x41u32); }
  if (cpu.sf != cpu.of) { pc = 0x12034dc5; continue; }
  pc = 0x12034d6c; continue;
 }
 0x12034d6c => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12034dc5; continue; }
  pc = 0x12034d71; continue;
 }
 0x12034d71 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12034d76 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x12350b04u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x1204100cu32); cpu.push(0x12034d84); cpu.call(t);
  { cpu.sub32(cpu.r32(0x12350b00u32), cpu.ebx); }
  { let v: u32 = cpu.r32(0x12041008u32); cpu.edi = v; }
  if cpu.zf { pc = 0x12034da0; continue; }
  pc = 0x12034d92; continue;
 }
 0x12034d92 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12034d95); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x12034d9c); f_12038114(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x12034da0; continue;
 }
 0x12034da0 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12034da9); f_12034dc7(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x12034dbc; continue; }
  pc = 0x12034db2; continue;
 }
 0x12034db2 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x12034db9); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12034dbf; continue;
 }
 0x12034dbc => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12034dbf); cpu.call(t);
  pc = 0x12034dbf; continue;
 }
 0x12034dbf => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12034dc5; continue;
 }
 0x12034dc5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034dc7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034dc7); }
 let mut pc: u32 = 0x12034dc7;
 loop { match pc {
 0x12034dc7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x1219e7dcu32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x12034df4; continue; }
  pc = 0x12034dd7; continue;
 }
 0x12034dd7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x41u32); }
  if (cpu.sf != cpu.of) { pc = 0x12034e8d; continue; }
  pc = 0x12034de3; continue;
 }
 0x12034de3 => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12034e8d; continue; }
  pc = 0x12034dec; continue;
 }
 0x12034dec => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  pc = 0x12034e8d; continue;
 }
 0x12034df4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x100u32; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if (cpu.sf == cpu.of) { pc = 0x12034e28; continue; }
  pc = 0x12034e03; continue;
 }
 0x12034e03 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12034e16; continue; }
  pc = 0x12034e0b; continue;
 }
 0x12034e0b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12034e12); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12034e20; continue;
 }
 0x12034e16 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x12034e20; continue;
 }
 0x12034e20 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12034e28; continue; }
  pc = 0x12034e24; continue;
 }
 0x12034e24 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x12034e8d; continue;
 }
 0x12034e28 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x12034e4c; continue; }
  pc = 0x12034e3d; continue;
 }
 0x12034e3d => {
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x12034e55; continue;
 }
 0x12034e4c => {
  { let v: u8 = cpu.r8(0x9u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12034e55; continue;
 }
 0x12034e55 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x1219e7dcu32); cpu.push(v); }
  cpu.push(0x12034e6f); f_12038945(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12034e24; continue; }
  pc = 0x12034e76; continue;
 }
 0x12034e76 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x12034e80; continue; }
  pc = 0x12034e7a; continue;
 }
 0x12034e7a => {
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x12034e8d; continue;
 }
 0x12034e80 => {
  { let v: u32 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x12034e8d; continue;
 }
 0x12034e8d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034e92(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034e92); }
 let mut pc: u32 = 0x12034e92;
 loop { match pc {
 0x12034e92 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xf8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.esi, 0x2u32); }
  if cpu.cf { pc = 0x12034fe1; continue; }
  pc = 0x12034eaa; continue;
 }
 0x12034eaa => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12034fe1; continue; }
  pc = 0x12034eb4; continue;
 }
 0x12034eb4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffff80u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffff08u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12034ed1; continue;
 }
 0x12034ed1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.edi; cpu.div32(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12034f11; continue; }
  pc = 0x12034ee2; continue;
 }
 0x12034ee2 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12034eed); f_12034fe6(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12034ef0; continue;
 }
 0x12034ef0 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(0x4u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x12034fe1; continue; }
  pc = 0x12034f05; continue;
 }
 0x12034f05 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  pc = 0x12034ed1; continue;
 }
 0x12034f11 => {
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12034f20); f_12035034(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x12034f28; continue;
 }
 0x12034f28 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12034f40; continue; }
  pc = 0x12034f35; continue;
 }
 0x12034f35 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x12034f3a); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12034f28; continue; }
  pc = 0x12034f40; continue;
 }
 0x12034f40 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.cf || cpu.zf) { pc = 0x12034f52; continue; }
  pc = 0x12034f47; continue;
 }
 0x12034f47 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x12034f4c); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.sf == cpu.of) { pc = 0x12034f40; continue; }
  pc = 0x12034f52; continue;
 }
 0x12034f52 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { cpu.sub32(cpu.edi, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.cf { pc = 0x12034f68; continue; }
  pc = 0x12034f5b; continue;
 }
 0x12034f5b => {
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12034f63); f_12035034(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x12034f28; continue;
 }
 0x12034f68 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12034f6e); f_12035034(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x12034fb1; continue; }
  pc = 0x12034f81; continue;
 }
 0x12034f81 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.edi); }
  if !cpu.cf { pc = 0x12034fa2; continue; }
  pc = 0x12034f8b; continue;
 }
 0x12034f8b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12034fa2; continue;
 }
 0x12034fa2 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x12034ef0; continue; }
  pc = 0x12034faa; continue;
 }
 0x12034faa => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x12034ed1; continue;
 }
 0x12034fb1 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x12034fca; continue; }
  pc = 0x12034fb5; continue;
 }
 0x12034fb5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12034fca; continue;
 }
 0x12034fca => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.cf { pc = 0x12034ef0; continue; }
  pc = 0x12034fd7; continue;
 }
 0x12034fd7 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x12034ed1; continue;
 }
 0x12034fe1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12034fe6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12034fe6); }
 let mut pc: u32 = 0x12034fe6;
 loop { match pc {
 0x12034fe6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x12035031; continue; }
  pc = 0x12034ff4; continue;
 }
 0x12034ff4 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12034ffe; continue;
 }
 0x12034ffe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x12035004; continue;
 }
 0x12035004 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203501a; continue; }
  pc = 0x12035008; continue;
 }
 0x12035008 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(0x1203500d); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12035015; continue; }
  pc = 0x12035013; continue;
 }
 0x12035013 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x12035015; continue;
 }
 0x12035015 => {
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  pc = 0x12035004; continue;
 }
 0x1203501a => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12035024); f_12035034(cpu);
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x8u32.wrapping_add(cpu.ebp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12034ffe; continue; }
  pc = 0x1203502f; continue;
 }
 0x1203502f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x12035031; continue;
 }
 0x12035031 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035034(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035034); }
 let mut pc: u32 = 0x12035034;
 loop { match pc {
 0x12035034 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x1203505e; continue; }
  pc = 0x12035041; continue;
 }
 0x12035041 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203505e; continue; }
  pc = 0x1203504c; continue;
 }
 0x1203504c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.esi = v; }
  pc = 0x12035050; continue;
 }
 0x12035050 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { pc = 0x12035050; continue; }
  pc = 0x1203505d; continue;
 }
 0x1203505d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1203505e; continue;
 }
 0x1203505e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035060); }
 let mut pc: u32 = 0x12035060;
 loop { match pc {
 0x12035060 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12035071); f_12036601(cpu);
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = 0x7u32; cpu.push(v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x12035081; continue;
 }
 0x12035081 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x12035081; continue; }
  pc = 0x1203509c; continue;
 }
 0x1203509c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x120350a9; continue; }
  pc = 0x120350a3; continue;
 }
 0x120350a3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x120350a9; continue;
 }
 0x120350a9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xffffffe0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x120350c9; continue; }
  pc = 0x120350c2; continue;
 }
 0x120350c2 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x120350c9; continue; }
  pc = 0x120350c6; continue;
 }
 0x120350c6 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x120350a9; continue;
 }
 0x120350c9 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x120350cb; continue;
 }
 0x120350cb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x120350ef; continue; }
  pc = 0x120350d1; continue;
 }
 0x120350d1 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xffffffe0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x120350eb; continue; }
  pc = 0x120350e8; continue;
 }
 0x120350e8 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x120350cb; continue;
 }
 0x120350eb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x120350ef; continue;
 }
 0x120350ef => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035110); }
 let mut pc: u32 = 0x12035110;
 loop { match pc {
 0x12035110 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1203511b); f_12038e58(cpu);
  cpu.push(0x12035120); f_1203512d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203512d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203512d); }
 let mut pc: u32 = 0x1203512d;
 loop { match pc {
 0x1203512d => {
  { let v = cpu.edx; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x120351a1; continue; }
  pc = 0x12035134; continue;
 }
 0x12035134 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x12035141; continue; }
  pc = 0x1203513c; continue;
 }
 0x1203513c => {
  cpu.push(0x12035141); f_12038de5(cpu);
  pc = 0x12035141; continue;
 }
 0x12035141 => {
  { cpu.sub32(cpu.eax, 0x3ff00000u32); }
  if !cpu.cf { pc = 0x12035175; continue; }
  pc = 0x12035148; continue;
 }
 0x12035148 => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) - cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  pc = 0x12035158; continue;
 }
 0x12035158 => {
  { cpu.sub32(cpu.r32(0x1219e6f8u32), 0x0u32); }
  if !cpu.zf { pc = 0x12038e6e; continue; }
  pc = 0x12035165; continue;
 }
 0x12035165 => {
  { let v: u32 = 0xdu32; cpu.edx = v; }
  { let v: u32 = 0x1204ac80u32; cpu.ecx = v; }
  pc = 0x12038e7b; continue;
 }
 0x12035175 => {
  if (!cpu.cf && !cpu.zf) { pc = 0x120351af; continue; }
  pc = 0x12035177; continue;
 }
 0x12035177 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x120351af; continue; }
  pc = 0x12035188; continue;
 }
 0x12035188 => {
  { let v: u32 = cpu.and32(cpu.ecx, 0x80000000u32); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if cpu.zf { pc = 0x12035196; continue; }
  pc = 0x12035192; continue;
 }
 0x12035192 => {
  { cpu.fpush(std::f64::consts::PI); }
  pc = 0x12035158; continue;
 }
 0x12035196 => {
  { cpu.fpush(0.0); }
  pc = 0x12035158; continue;
 }
 0x1203519a => {
  cpu.push(0x1203519f); f_12038dfc(cpu);
  pc = 0x120351bc; continue;
 }
 0x120351a1 => {
  { cpu.and32(cpu.eax, 0xfffffu32); }
  if !cpu.zf { pc = 0x1203519a; continue; }
  pc = 0x120351a8; continue;
 }
 0x120351a8 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x1203519a; continue; }
  pc = 0x120351af; continue;
 }
 0x120351af => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1204b360u32); cpu.fpush(v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x120351bc; continue;
 }
 0x120351bc => {
  { cpu.sub32(cpu.r32(0x1219e6f8u32), 0x0u32); }
  if !cpu.zf { pc = 0x12038e6e; continue; }
  pc = 0x120351c9; continue;
 }
 0x120351c9 => {
  { let v: u32 = 0xdu32; cpu.edx = v; }
  { let v: u32 = 0x1204ac80u32; cpu.ecx = v; }
  cpu.push(0x120351d9); f_12038d87(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038e6e => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x12038e79; continue; }
  pc = 0x12038e76; continue;
 }
 0x12038e76 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x12038e79; continue;
 }
 0x12038e79 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038e7b => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x27fu16); }
  if cpu.zf { pc = 0x12038ea3; continue; }
  pc = 0x12038e85; continue;
 }
 0x12038e85 => {
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x12038ea0; continue; }
  pc = 0x12038e8b; continue;
 }
 0x12038e8b => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x12038ea0; continue; }
  pc = 0x12038e94; continue;
 }
 0x12038e94 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x12038e9e); f_12038d87(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038ea0 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x12038ea3; continue;
 }
 0x12038ea3 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035400); }
 let mut pc: u32 = 0x12035400;
 loop { match pc {
 0x12035400 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1203540b); f_12038e58(cpu);
  cpu.push(0x12035410); f_1203541d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203541d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203541d); }
 let mut pc: u32 = 0x1203541d;
 loop { match pc {
 0x1203541d => {
  { let v = cpu.edx; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x12035491; continue; }
  pc = 0x12035424; continue;
 }
 0x12035424 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x12035431; continue; }
  pc = 0x1203542c; continue;
 }
 0x1203542c => {
  cpu.push(0x12035431); f_12038de5(cpu);
  pc = 0x12035431; continue;
 }
 0x12035431 => {
  { cpu.sub32(cpu.eax, 0x3ff00000u32); }
  if !cpu.cf { pc = 0x12035463; continue; }
  pc = 0x12035438; continue;
 }
 0x12035438 => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) - cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  pc = 0x12035446; continue;
 }
 0x12035446 => {
  { cpu.sub32(cpu.r32(0x1219e6f8u32), 0x0u32); }
  if !cpu.zf { pc = 0x12038e6e; continue; }
  pc = 0x12035453; continue;
 }
 0x12035453 => {
  { let v: u32 = 0xeu32; cpu.edx = v; }
  { let v: u32 = 0x1204aca0u32; cpu.ecx = v; }
  pc = 0x12038e7b; continue;
 }
 0x12035463 => {
  if (!cpu.cf && !cpu.zf) { pc = 0x1203549f; continue; }
  pc = 0x12035465; continue;
 }
 0x12035465 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203549f; continue; }
  pc = 0x12035476; continue;
 }
 0x12035476 => {
  { let v: u32 = cpu.and32(cpu.ecx, 0x80000000u32); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1204b36au32); cpu.fpush(v); }
  if cpu.zf { pc = 0x12035446; continue; }
  pc = 0x12035486; continue;
 }
 0x12035486 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x12035446; continue;
 }
 0x1203548a => {
  cpu.push(0x1203548f); f_12038dfc(cpu);
  pc = 0x120354ac; continue;
 }
 0x12035491 => {
  { cpu.and32(cpu.eax, 0xfffffu32); }
  if !cpu.zf { pc = 0x1203548a; continue; }
  pc = 0x12035498; continue;
 }
 0x12035498 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x1203548a; continue; }
  pc = 0x1203549f; continue;
 }
 0x1203549f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1204b360u32); cpu.fpush(v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x120354ac; continue;
 }
 0x120354ac => {
  { cpu.sub32(cpu.r32(0x1219e6f8u32), 0x0u32); }
  if !cpu.zf { pc = 0x12038e6e; continue; }
  pc = 0x120354b9; continue;
 }
 0x120354b9 => {
  { let v: u32 = 0xeu32; cpu.edx = v; }
  { let v: u32 = 0x1204aca0u32; cpu.ecx = v; }
  cpu.push(0x120354c9); f_12038d87(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038e6e => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 0x27fu16); }
  if cpu.zf { pc = 0x12038e79; continue; }
  pc = 0x12038e76; continue;
 }
 0x12038e76 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x12038e79; continue;
 }
 0x12038e79 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038e7b => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x27fu16); }
  if cpu.zf { pc = 0x12038ea3; continue; }
  pc = 0x12038e85; continue;
 }
 0x12038e85 => {
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x12038ea0; continue; }
  pc = 0x12038e8b; continue;
 }
 0x12038e8b => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u16 = cpu.and16((cpu.eax as u16), 0x20u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x12038ea0; continue; }
  pc = 0x12038e94; continue;
 }
 0x12038e94 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x12038e9e); f_12038d87(cpu);
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038ea0 => {
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  pc = 0x12038ea3; continue;
 }
 0x12038ea3 => {
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120354cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120354cb); }
 let mut pc: u32 = 0x120354cb;
 loop { match pc {
 0x120354cb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x1219e7dcu32), cpu.ebx); }
  if !cpu.zf { pc = 0x120354e9; continue; }
  pc = 0x120354d6; continue;
 }
 0x120354d6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x12035538; continue; }
  pc = 0x120354df; continue;
 }
 0x120354df => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12035538; continue; }
  pc = 0x120354e4; continue;
 }
 0x120354e4 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120354e9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x12350b04u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x1204100cu32); cpu.push(0x120354f7); cpu.call(t);
  { cpu.sub32(cpu.r32(0x12350b00u32), cpu.ebx); }
  { let v: u32 = cpu.r32(0x12041008u32); cpu.edi = v; }
  if cpu.zf { pc = 0x12035513; continue; }
  pc = 0x12035505; continue;
 }
 0x12035505 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12035508); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x1203550f); f_12038114(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x12035513; continue;
 }
 0x12035513 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1203551c); f_1203553a(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1203552f; continue; }
  pc = 0x12035525; continue;
 }
 0x12035525 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x1203552c); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12035532; continue;
 }
 0x1203552f => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12035532); cpu.call(t);
  pc = 0x12035532; continue;
 }
 0x12035532 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12035538; continue;
 }
 0x12035538 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203553a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203553a); }
 let mut pc: u32 = 0x1203553a;
 loop { match pc {
 0x1203553a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x1219e7dcu32), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  if !cpu.zf { pc = 0x12035565; continue; }
  pc = 0x12035548; continue;
 }
 0x12035548 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x12035603; continue; }
  pc = 0x12035554; continue;
 }
 0x12035554 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12035603; continue; }
  pc = 0x1203555d; continue;
 }
 0x1203555d => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  pc = 0x12035603; continue;
 }
 0x12035565 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if (cpu.sf == cpu.of) { pc = 0x12035598; continue; }
  pc = 0x12035570; continue;
 }
 0x12035570 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12035585; continue; }
  pc = 0x12035579; continue;
 }
 0x12035579 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12035581); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12035590; continue;
 }
 0x12035585 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x2u32; cpu.eax = v; }
  pc = 0x12035590; continue;
 }
 0x12035590 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12035598; continue; }
  pc = 0x12035594; continue;
 }
 0x12035594 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x12035603; continue;
 }
 0x12035598 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x120355bb; continue; }
  pc = 0x120355ad; continue;
 }
 0x120355ad => {
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x120355c4; continue;
 }
 0x120355bb => {
  { let v: u8 = cpu.r8(0x9u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x120355c4; continue;
 }
 0x120355c4 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x200u32; cpu.push(v); }
  { let v = cpu.r32(0x1219e7dcu32); cpu.push(v); }
  cpu.push(0x120355e4); f_12038945(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12035594; continue; }
  pc = 0x120355eb; continue;
 }
 0x120355eb => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x120355f6; continue; }
  pc = 0x120355f0; continue;
 }
 0x120355f0 => {
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x12035603; continue;
 }
 0x120355f6 => {
  { let v: u32 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x12035603; continue;
 }
 0x12035603 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035606(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035606); }
 let mut pc: u32 = 0x12035606;
 loop { match pc {
 0x12035606 => {
  { let v = cpu.r32(0x1219e7f8u32); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12035615); f_12035618(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035618(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035618); }
 let mut pc: u32 = 0x12035618;
 loop { match pc {
 0x12035618 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12035641; continue; }
  pc = 0x1203561f; continue;
 }
 0x1203561f => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12035628); f_12035644(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12035643; continue; }
  pc = 0x1203562d; continue;
 }
 0x1203562d => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), cpu.eax); }
  if cpu.zf { pc = 0x12035643; continue; }
  pc = 0x12035633; continue;
 }
 0x12035633 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1203563c); f_120392fc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203561f; continue; }
  pc = 0x12035641; continue;
 }
 0x12035641 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12035643; continue;
 }
 0x12035643 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035644(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035644); }
 let mut pc: u32 = 0x12035644;
 loop { match pc {
 0x12035644 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x1204b3f0u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12035673; continue; }
  pc = 0x12035652; continue;
 }
 0x12035652 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12035659); f_12038114(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203565f); f_1203975c(cpu);
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x12035668); f_12038175(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x12035673; continue; }
  pc = 0x1203566f; continue;
 }
 0x1203566f => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1203568f; continue;
 }
 0x12035673 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1203567a; continue; }
  pc = 0x12035677; continue;
 }
 0x12035677 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1203567a; continue;
 }
 0x1203567a => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0xfffffff0u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041010u32); cpu.push(0x1203568f); cpu.call(t);
  pc = 0x1203568f; continue;
 }
 0x1203568f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035692(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035692); }
 let mut pc: u32 = 0x12035692;
 loop { match pc {
 0x12035692 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120356d8; continue; }
  pc = 0x1203569b; continue;
 }
 0x1203569b => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x120356a2); f_12038114(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120356a8); f_12039406(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x120356c1; continue; }
  pc = 0x120356ae; continue;
 }
 0x120356ae => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120356b5); f_12039431(cpu);
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x120356bc); f_12038175(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120356c1 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x120356c8); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041014u32); cpu.push(0x120356d8); cpu.call(t);
  pc = 0x120356d8; continue;
 }
 0x120356d8 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120356da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120356da); }
 let mut pc: u32 = 0x120356da;
 loop { match pc {
 0x120356da => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1203576f; continue; }
  pc = 0x120356e7; continue;
 }
 0x120356e7 => {
  let t = cpu.r32(0x1204101cu32); cpu.push(0x120356ed); cpu.call(t);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1219e718u32, v); }
  cpu.push(0x120356f9); f_12039317(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203573a; continue; }
  pc = 0x120356fe; continue;
 }
 0x120356fe => {
  { let v: u32 = cpu.r32(0x1219e718u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x1219e719u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.r32(0x1219e718u32), 16u32); cpu.w32(0x1219e718u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1219e720u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1219e724u32, v); }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1219e71cu32, v); }
  cpu.push(0x12035731); f_1203657c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203573e; continue; }
  pc = 0x12035735; continue;
 }
 0x12035735 => {
  cpu.push(0x1203573a); f_12039353(cpu);
  pc = 0x1203573a; continue;
 }
 0x1203573a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x120357b0; continue;
 }
 0x1203573e => {
  let t = cpu.r32(0x12041018u32); cpu.push(0x12035744); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x12351b34u32, v); }
  cpu.push(0x1203574e); f_1203a41d(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1219e704u32, v); }
  cpu.push(0x12035758); f_12039f07(cpu);
  cpu.push(0x1203575d); f_1203a1d0(cpu);
  cpu.push(0x12035762); f_1203a117(cpu);
  cpu.push(0x12035767); f_120368a0(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x1219e700u32)); cpu.w32(0x1219e700u32, v); }
  pc = 0x120357ad; continue;
 }
 0x1203576f => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x120357a1; continue; }
  pc = 0x12035775; continue;
 }
 0x12035775 => {
  { cpu.sub32(cpu.r32(0x1219e700u32), cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203573a; continue; }
  pc = 0x1203577d; continue;
 }
 0x1203577d => {
  { let v: u32 = cpu.dec32(cpu.r32(0x1219e700u32)); cpu.w32(0x1219e700u32, v); }
  { cpu.sub32(cpu.r32(0x1219e750u32), cpu.ecx); }
  if !cpu.zf { pc = 0x12035790; continue; }
  pc = 0x1203578b; continue;
 }
 0x1203578b => {
  cpu.push(0x12035790); f_120368de(cpu);
  pc = 0x12035790; continue;
 }
 0x12035790 => {
  cpu.push(0x12035795); f_1203a0c3(cpu);
  cpu.push(0x1203579a); f_120365d0(cpu);
  cpu.push(0x1203579f); f_12039353(cpu);
  pc = 0x120357ad; continue;
 }
 0x120357a1 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x120357ad; continue; }
  pc = 0x120357a6; continue;
 }
 0x120357a6 => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x120357ac); f_12036668(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120357ad; continue;
 }
 0x120357ad => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x120357b0; continue;
 }
 0x120357b0 => {
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120357b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120357b3); }
 let mut pc: u32 = 0x120357b3;
 loop { match pc {
 0x120357b3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x120357cf; continue; }
  pc = 0x120357c6; continue;
 }
 0x120357c6 => {
  { cpu.sub32(cpu.r32(0x1219e700u32), 0x0u32); }
  pc = 0x120357f5; continue;
 }
 0x120357cf => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x120357d9; continue; }
  pc = 0x120357d4; continue;
 }
 0x120357d4 => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if !cpu.zf { pc = 0x120357fb; continue; }
  pc = 0x120357d9; continue;
 }
 0x120357d9 => {
  { let v: u32 = cpu.r32(0x12351b38u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120357eb; continue; }
  pc = 0x120357e2; continue;
 }
 0x120357e2 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x120357e7); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120357f7; continue; }
  pc = 0x120357eb; continue;
 }
 0x120357eb => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x120357f3); f_120356da(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  pc = 0x120357f5; continue;
 }
 0x120357f5 => {
  if !cpu.zf { pc = 0x120357fb; continue; }
  pc = 0x120357f7; continue;
 }
 0x120357f7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12035849; continue;
 }
 0x120357fb => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12035803); f_1203a54f(cpu);
  { cpu.sub32(cpu.esi, 0x1u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x12035817; continue; }
  pc = 0x1203580b; continue;
 }
 0x1203580b => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12035846; continue; }
  pc = 0x1203580f; continue;
 }
 0x1203580f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12035817); f_120356da(cpu);
  pc = 0x12035817; continue;
 }
 0x12035817 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12035820; continue; }
  pc = 0x1203581b; continue;
 }
 0x1203581b => {
  { cpu.sub32(cpu.esi, 0x3u32); }
  if !cpu.zf { pc = 0x12035846; continue; }
  pc = 0x12035820; continue;
 }
 0x12035820 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12035828); f_120356da(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203582f; continue; }
  pc = 0x1203582c; continue;
 }
 0x1203582c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) & cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203582f; continue;
 }
 0x1203582f => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12035846; continue; }
  pc = 0x12035835; continue;
 }
 0x12035835 => {
  { let v: u32 = cpu.r32(0x12351b38u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12035846; continue; }
  pc = 0x1203583e; continue;
 }
 0x1203583e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x12035843); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12035846; continue;
 }
 0x12035846 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x12035849; continue;
 }
 0x12035849 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035850); }
 let mut pc: u32 = 0x12035850;
 loop { match pc {
 0x12035850 => {
  { let v: u32 = cpu.r32(0x1219e70cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x12035867; continue; }
  pc = 0x1203585a; continue;
 }
 0x1203585a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203586c; continue; }
  pc = 0x1203585e; continue;
 }
 0x1203585e => {
  { cpu.sub32(cpu.r32(0x1219e710u32), 0x1u32); }
  if !cpu.zf { pc = 0x1203586c; continue; }
  pc = 0x12035867; continue;
 }
 0x12035867 => {
  cpu.push(0x1203586c); f_1203a555(cpu);
  pc = 0x1203586c; continue;
 }
 0x1203586c => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12035875); f_1203a58e(cpu);
  { let v = 0xffu32; cpu.push(v); }
  let t = cpu.r32(0x1204aca8u32); cpu.push(0x12035880); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035883(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035883); }
 let mut pc: u32 = 0x12035883;
 loop { match pc {
 0x12035883 => {
  { let v = 0x30000u32; cpu.push(v); }
  { let v = 0x10000u32; cpu.push(v); }
  cpu.push(0x12035892); f_1203a716(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120358d3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120358d3); }
 let mut pc: u32 = 0x120358d3;
 loop { match pc {
 0x12035895 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.rf64(0x12041508u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x12041500u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0xfffffff0u32.wrapping_add(cpu.ebp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffe8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041178u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x120358cf; continue; }
  pc = 0x120358ca; continue;
 }
 0x120358ca => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120358cf => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120358d3 => {
  { let v = 0x1204152cu32; cpu.push(v); }
  let t = cpu.r32(0x12041024u32); cpu.push(0x120358de); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120358f7; continue; }
  pc = 0x120358e2; continue;
 }
 0x120358e2 => {
  { let v = 0x12041510u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041020u32); cpu.push(0x120358ee); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120358f7; continue; }
  pc = 0x120358f2; continue;
 }
 0x120358f2 => {
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x120358f6); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120358f7 => {
  pc = 0x12035895; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120358fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120358fc); }
 let mut pc: u32 = 0x120358fc;
 loop { match pc {
 0x120358fc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203590a); f_12034d58(cpu);
  { cpu.sub32(cpu.eax, 0x65u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203593c; continue; }
  pc = 0x12035910; continue;
 }
 0x12035910 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12035929; continue; }
  pc = 0x1203591a; continue;
 }
 0x1203591a => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12035925); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12035938; continue;
 }
 0x12035929 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x12035938; continue;
 }
 0x12035938 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12035910; continue; }
  pc = 0x1203593c; continue;
 }
 0x1203593c => {
  { let v: u8 = cpu.r8(0x1204af00u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x12035947; continue;
 }
 0x12035947 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x12035947; continue; }
  pc = 0x12035954; continue;
 }
 0x12035954 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035956(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035956); }
 let mut pc: u32 = 0x12035956;
 loop { match pc {
 0x12035956 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1204af00u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x12035972; continue; }
  pc = 0x12035966; continue;
 }
 0x12035966 => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x12035972; continue; }
  pc = 0x1203596a; continue;
 }
 0x1203596a => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x12035966; continue; }
  pc = 0x12035972; continue;
 }
 0x12035972 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x120359a3; continue; }
  pc = 0x12035979; continue;
 }
 0x12035979 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1203598c; continue; }
  pc = 0x1203597f; continue;
 }
 0x1203597f => {
  { cpu.sub8((cpu.ecx as u8), 0x65u8); }
  if cpu.zf { pc = 0x1203598c; continue; }
  pc = 0x12035984; continue;
 }
 0x12035984 => {
  { cpu.sub8((cpu.ecx as u8), 0x45u8); }
  if cpu.zf { pc = 0x1203598c; continue; }
  pc = 0x12035989; continue;
 }
 0x12035989 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x12035979; continue;
 }
 0x1203598c => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x1203598e; continue;
 }
 0x1203598e => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if cpu.zf { pc = 0x1203598e; continue; }
  pc = 0x12035994; continue;
 }
 0x12035994 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x12035999; continue; }
  pc = 0x12035998; continue;
 }
 0x12035998 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x12035999; continue;
 }
 0x12035999 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x12035999; continue; }
  pc = 0x120359a3; continue;
 }
 0x120359a3 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120359a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120359a4); }
 let mut pc: u32 = 0x120359a4;
 loop { match pc {
 0x120359a4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041448u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x120359b9; continue; }
  pc = 0x120359b5; continue;
 }
 0x120359b5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120359b9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120359bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120359bc); }
 let mut pc: u32 = 0x120359bc;
 loop { match pc {
 0x120359bc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  if cpu.zf { pc = 0x120359e5; continue; }
  pc = 0x120359ca; continue;
 }
 0x120359ca => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120359d3); f_1203abd9(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120359e5 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120359ee); f_1203ac06(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120359fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120359fa); }
 let mut pc: u32 = 0x120359fa;
 loop { match pc {
 0x120359fa => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12035a18); f_1203acaa(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12035a40); f_1203ac33(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035a52); f_12035a5b(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035a5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035a5b); }
 let mut pc: u32 = 0x12035a5b;
 loop { match pc {
 0x12035a5b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x12035a89; continue; }
  pc = 0x12035a6e; continue;
 }
 0x12035a6e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12035a87); f_12035cfd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12035a89; continue;
 }
 0x12035a89 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if !cpu.zf { pc = 0x12035a96; continue; }
  pc = 0x12035a90; continue;
 }
 0x12035a90 => {
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x12035a96; continue;
 }
 0x12035a96 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12035aad; continue; }
  pc = 0x12035a9b; continue;
 }
 0x12035a9b => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1204af00u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12035aad; continue;
 }
 0x12035aad => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  { let v = 0x12041538u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12035ac5); f_1203adc0(cpu);
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  if cpu.zf { pc = 0x12035ad1; continue; }
  pc = 0x12035ace; continue;
 }
 0x12035ace => {
  { let v: u8 = 0x45u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12035ad1; continue;
 }
 0x12035ad1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if cpu.zf { pc = 0x12035b16; continue; }
  pc = 0x12035ada; continue;
 }
 0x12035ada => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.sf { pc = 0x12035ae5; continue; }
  pc = 0x12035ae0; continue;
 }
 0x12035ae0 => {
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12035ae5; continue;
 }
 0x12035ae5 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0x64u32); }
  if (cpu.sf != cpu.of) { pc = 0x12035afc; continue; }
  pc = 0x12035aeb; continue;
 }
 0x12035aeb => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0x64u32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x12035afc; continue;
 }
 0x12035afc => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  if (cpu.sf != cpu.of) { pc = 0x12035b13; continue; }
  pc = 0x12035b02; continue;
 }
 0x12035b02 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0xau32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x12035b13; continue;
 }
 0x12035b13 => {
  { let v: u8 = cpu.add8(cpu.r8(0x1u32.wrapping_add(cpu.ecx)), (cpu.ebx as u8)); cpu.w8(0x1u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12035b16; continue;
 }
 0x12035b16 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035b1d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035b1d); }
 let mut pc: u32 = 0x12035b1d;
 loop { match pc {
 0x12035b1d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12035b3b); f_1203acaa(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12035b5a); f_1203ac33(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035b69); f_12035b72(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035b72(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035b72); }
 let mut pc: u32 = 0x12035b72;
 loop { match pc {
 0x12035b72 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x12035ba2; continue; }
  pc = 0x12035b88; continue;
 }
 0x12035b88 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x12035ba2; continue; }
  pc = 0x12035b8d; continue;
 }
 0x12035b8d => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x1u32.wrapping_add(cpu.eax), v); }
  pc = 0x12035ba2; continue;
 }
 0x12035ba2 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  if !cpu.zf { pc = 0x12035baf; continue; }
  pc = 0x12035ba9; continue;
 }
 0x12035ba9 => {
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  pc = 0x12035baf; continue;
 }
 0x12035baf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12035bc6; continue; }
  pc = 0x12035bb6; continue;
 }
 0x12035bb6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12035bbe); f_12035cfd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x12035bc8; continue;
 }
 0x12035bc6 => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x12035bc8; continue;
 }
 0x12035bc8 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12035c12; continue; }
  pc = 0x12035bce; continue;
 }
 0x12035bce => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12035bd6); f_12035cfd(cpu);
  { let v: u8 = cpu.r8(0x1204af00u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x12035c12; continue; }
  pc = 0x12035be7; continue;
 }
 0x12035be7 => {
  { cpu.sub8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x12035bf1; continue; }
  pc = 0x12035bed; continue;
 }
 0x12035bed => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  pc = 0x12035bf8; continue;
 }
 0x12035bf1 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x12035bfb; continue; }
  pc = 0x12035bf8; continue;
 }
 0x12035bf8 => {
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12035bfb; continue;
 }
 0x12035bfb => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12035c04); f_12035cfd(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12035c0f); f_1203aeb0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x12035c12; continue;
 }
 0x12035c12 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035c19(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035c19); }
 let mut pc: u32 = 0x12035c19;
 loop { match pc {
 0x12035c19 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12035c39); f_1203acaa(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12035c5b); f_1203ac33(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, 0xfffffffcu32); }
  if (cpu.sf != cpu.of) { pc = 0x12035c92; continue; }
  pc = 0x12035c6c; continue;
 }
 0x12035c6c => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x12035c92; continue; }
  pc = 0x12035c70; continue;
 }
 0x12035c70 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x12035c7e; continue; }
  pc = 0x12035c74; continue;
 }
 0x12035c74 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x12035c74; continue; }
  pc = 0x12035c7b; continue;
 }
 0x12035c7b => {
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.edi)) & (cpu.eax as u8); cpu.w8(0xfffffffeu32.wrapping_add(cpu.edi), v); }
  pc = 0x12035c7e; continue;
 }
 0x12035c7e => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035c8d); f_12035b72(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x12035ca7; continue;
 }
 0x12035c92 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035ca4); f_12035a5b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x12035ca7; continue;
 }
 0x12035ca7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035cac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035cac); }
 let mut pc: u32 = 0x12035cac;
 loop { match pc {
 0x12035cac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x65u32); }
  if cpu.zf { pc = 0x12035ce7; continue; }
  pc = 0x12035cb5; continue;
 }
 0x12035cb5 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x45u32); }
  if cpu.zf { pc = 0x12035ce7; continue; }
  pc = 0x12035cbb; continue;
 }
 0x12035cbb => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x66u32); }
  if !cpu.zf { pc = 0x12035cd4; continue; }
  pc = 0x12035cc1; continue;
 }
 0x12035cc1 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035ccf); f_12035b1d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12035cd4 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035ce5); f_12035c19(cpu);
  pc = 0x12035cf8; continue;
 }
 0x12035ce7 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035cf8); f_120359fa(cpu);
  pc = 0x12035cf8; continue;
 }
 0x12035cf8 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035cfd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035cfd); }
 let mut pc: u32 = 0x12035cfd;
 loop { match pc {
 0x12035cfd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x12035d20; continue; }
  pc = 0x12035d06; continue;
 }
 0x12035d06 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12035d11); f_12037f10(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12035d1c); f_1203af10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12035d20; continue;
 }
 0x12035d20 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035d22(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035d22); }
 let mut pc: u32 = 0x12035d22;
 loop { match pc {
 0x12035d22 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x19930520u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edi); }
  if cpu.zf { pc = 0x12035d38; continue; }
  pc = 0x12035d33; continue;
 }
 0x12035d33 => {
  cpu.push(0x12035d38); f_12036769(cpu);
  pc = 0x12035d38; continue;
 }
 0x12035d38 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x66u8); }
  if cpu.zf { pc = 0x12035d60; continue; }
  pc = 0x12035d41; continue;
 }
 0x12035d41 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x12035db6; continue; }
  pc = 0x12035d47; continue;
 }
 0x12035d47 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12035db6; continue; }
  pc = 0x12035d4d; continue;
 }
 0x12035d4d => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035d5b); f_12036077(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x12035db6; continue;
 }
 0x12035d60 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x12035db6; continue; }
  pc = 0x12035d66; continue;
 }
 0x12035d66 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x12035d9a; continue; }
  pc = 0x12035d6e; continue;
 }
 0x12035d6e => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x12035d9a; continue; }
  pc = 0x12035d73; continue;
 }
 0x12035d73 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x12035d9a; continue; }
  pc = 0x12035d7d; continue;
 }
 0x12035d7d => {
  { let v: u32 = cpu.r8(0x24u32.wrapping_add(cpu.ebp)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ecx; cpu.push(0x12035d95); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x12035db9; continue;
 }
 0x12035d9a => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12035db3); f_12035dbd(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x12035db6; continue;
 }
 0x12035db6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x12035db9; continue;
 }
 0x12035db9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035dbd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035dbd); }
 let mut pc: u32 = 0x12035dbd;
 loop { match pc {
 0x12035dbd => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffecu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x12035ddd; continue; }
  pc = 0x12035dd5; continue;
 }
 0x12035dd5 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf != cpu.of) { pc = 0x12035de2; continue; }
  pc = 0x12035ddd; continue;
 }
 0x12035ddd => {
  cpu.push(0x12035de2); f_12036769(cpu);
  pc = 0x12035de2; continue;
 }
 0x12035de2 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xe06d7363u32; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x19930520u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x12035f45; continue; }
  pc = 0x12035dfa; continue;
 }
 0x12035dfa => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x12035e62; continue; }
  pc = 0x12035e00; continue;
 }
 0x12035e00 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x12035e62; continue; }
  pc = 0x12035e05; continue;
 }
 0x12035e05 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x12035e62; continue; }
  pc = 0x12035e0b; continue;
 }
 0x12035e0b => {
  cpu.push(0x12035e10); f_12036601(cpu);
  { cpu.sub32(cpu.r32(0x6cu32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x12035f40; continue; }
  pc = 0x12035e1a; continue;
 }
 0x12035e1a => {
  cpu.push(0x12035e1f); f_12036601(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  cpu.push(0x12035e27); f_12036601(cpu);
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12035e39); f_1203b24e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12035e44; continue; }
  pc = 0x12035e3f; continue;
 }
 0x12035e3f => {
  cpu.push(0x12035e44); f_12036769(cpu);
  pc = 0x12035e44; continue;
 }
 0x12035e44 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x12035f45; continue; }
  pc = 0x12035e4c; continue;
 }
 0x12035e4c => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x12035e62; continue; }
  pc = 0x12035e52; continue;
 }
 0x12035e52 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x12035e62; continue; }
  pc = 0x12035e57; continue;
 }
 0x12035e57 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x12035e62; continue; }
  pc = 0x12035e5d; continue;
 }
 0x12035e5d => {
  cpu.push(0x12035e62); f_12036769(cpu);
  pc = 0x12035e62; continue;
 }
 0x12035e62 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x12035f45; continue; }
  pc = 0x12035e6a; continue;
 }
 0x12035e6a => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x12035f45; continue; }
  pc = 0x12035e74; continue;
 }
 0x12035e74 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x12035f45; continue; }
  pc = 0x12035e7d; continue;
 }
 0x12035e7d => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035e94); f_12034342(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x12035e99; continue;
 }
 0x12035e99 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x12035f30; continue; }
  pc = 0x12035ea5; continue;
 }
 0x12035ea5 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12035f25; continue; }
  pc = 0x12035ea9; continue;
 }
 0x12035ea9 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12035f25; continue; }
  pc = 0x12035eae; continue;
 }
 0x12035eae => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12035f22; continue; }
  pc = 0x12035ebe; continue;
 }
 0x12035ebe => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12035eef; continue; }
  pc = 0x12035ed0; continue;
 }
 0x12035ed0 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035edd); f_1203601a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12035efe; continue; }
  pc = 0x12035ee4; continue;
 }
 0x12035ee4 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12035ed0; continue; }
  pc = 0x12035eef; continue;
 }
 0x12035eef => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0x10u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12035ebe; continue; }
  pc = 0x12035efc; continue;
 }
 0x12035efc => {
  pc = 0x12035f22; continue;
 }
 0x12035efe => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12035f1f); f_12036115(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  pc = 0x12035f22; continue;
 }
 0x12035f22 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x12035f25; continue;
 }
 0x12035f25 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x12035e99; continue;
 }
 0x12035f30 => {
  { cpu.sub8(cpu.r8(0x1cu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x12035f40; continue; }
  pc = 0x12035f36; continue;
 }
 0x12035f36 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12035f3e); f_12036499(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12035f40; continue;
 }
 0x12035f40 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12035f45 => {
  { cpu.sub8(cpu.r8(0x1cu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12035f6b; continue; }
  pc = 0x12035f4b; continue;
 }
 0x12035f4b => {
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12035f66); f_12035f70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x12035f40; continue;
 }
 0x12035f6b => {
  pc = 0x12036708; continue;
 }
 0x12036708 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041588u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036737); f_12036601(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1203675b; continue; }
  pc = 0x1203673c; continue;
 }
 0x1203673c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036748); f_12036601(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1203674b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203675b; continue;
 }
 0x1203675b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036764); f_12036764(cpu);
  f_12036764(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12035f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12035f70); }
 let mut pc: u32 = 0x12035f70;
 loop { match pc {
 0x12035f70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12035f7c); f_12036601(cpu);
  { cpu.sub32(cpu.r32(0x68u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x12035fa3; continue; }
  pc = 0x12035f82; continue;
 }
 0x12035f82 => {
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035f9c); f_12034217(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12036016; continue; }
  pc = 0x12035fa3; continue;
 }
 0x12035fa3 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12035fba); f_12034342(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x12035fbf; continue;
 }
 0x12035fbf => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x12036016; continue; }
  pc = 0x12035fc7; continue;
 }
 0x12035fc7 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x0u32.wrapping_add(cpu.esi))); }
  if (cpu.sf != cpu.of) { pc = 0x1203600e; continue; }
  pc = 0x12035fcb; continue;
 }
 0x12035fcb => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203600e; continue; }
  pc = 0x12035fd0; continue;
 }
 0x12035fd0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x12035fe8; continue; }
  pc = 0x12035fe2; continue;
 }
 0x12035fe2 => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x1203600e; continue; }
  pc = 0x12035fe8; continue;
 }
 0x12035fe8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffff0u32); cpu.eax = v; }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203600b); f_12036115(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  pc = 0x1203600e; continue;
 }
 0x1203600e => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  pc = 0x12035fbf; continue;
 }
 0x12036016 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203601a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203601a); }
 let mut pc: u32 = 0x1203601a;
 loop { match pc {
 0x1203601a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036071; continue; }
  pc = 0x12036027; continue;
 }
 0x12036027 => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x0u8); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if cpu.zf { pc = 0x12036071; continue; }
  pc = 0x12036030; continue;
 }
 0x12036030 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1203604b; continue; }
  pc = 0x1203603b; continue;
 }
 0x1203603b => {
  { let v: u32 = cpu.ecx.wrapping_add(0x8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12036045); f_12038190(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203606d; continue; }
  pc = 0x1203604b; continue;
 }
 0x1203604b => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x2u8); }
  if cpu.zf { pc = 0x12036055; continue; }
  pc = 0x12036050; continue;
 }
 0x12036050 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x8u8); }
  if cpu.zf { pc = 0x1203606d; continue; }
  pc = 0x12036055; continue;
 }
 0x12036055 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x12036064; continue; }
  pc = 0x1203605f; continue;
 }
 0x1203605f => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x1u8); }
  if cpu.zf { pc = 0x1203606d; continue; }
  pc = 0x12036064; continue;
 }
 0x12036064 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x12036071; continue; }
  pc = 0x12036068; continue;
 }
 0x12036068 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x2u8); }
  if !cpu.zf { pc = 0x12036071; continue; }
  pc = 0x1203606d; continue;
 }
 0x1203606d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12036074; continue;
 }
 0x12036071 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x12036074; continue;
 }
 0x12036074 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036077(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036077); }
 let mut pc: u32 = 0x12036077;
 loop { match pc {
 0x12036077 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041540u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x120360a9; continue;
 }
 0x120360a9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x12036103; continue; }
  pc = 0x120360ae; continue;
 }
 0x120360ae => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120360b8; continue; }
  pc = 0x120360b3; continue;
 }
 0x120360b3 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x120360bd; continue; }
  pc = 0x120360b8; continue;
 }
 0x120360b8 => {
  cpu.push(0x120360bd); f_12036769(cpu);
  pc = 0x120360bd; continue;
 }
 0x120360bd => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120360d8; continue; }
  pc = 0x120360cc; continue;
 }
 0x120360cc => {
  { let v = 0x103u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120360d8); f_12036530(cpu);
  pc = 0x120360d8; continue;
 }
 0x120360d8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120360f8; continue;
 }
 0x120360f8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120360a9; continue;
 }
 0x12036103 => {
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120360de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120360de); }
 let mut pc: u32 = 0x120360de;
 loop { match pc {
 0x120360de => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x120360e6); f_120346d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120360e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120360e8); }
 let mut pc: u32 = 0x120360e8;
 loop { match pc {
 0x120360a9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x12036103; continue; }
  pc = 0x120360ae; continue;
 }
 0x120360ae => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120360b8; continue; }
  pc = 0x120360b3; continue;
 }
 0x120360b3 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x120360bd; continue; }
  pc = 0x120360b8; continue;
 }
 0x120360b8 => {
  cpu.push(0x120360bd); f_12036769(cpu);
  pc = 0x120360bd; continue;
 }
 0x120360bd => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120360d8; continue; }
  pc = 0x120360cc; continue;
 }
 0x120360cc => {
  { let v = 0x103u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120360d8); f_12036530(cpu);
  pc = 0x120360d8; continue;
 }
 0x120360d8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120360f8; continue;
 }
 0x120360e8 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x120360f8; continue;
 }
 0x120360f8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120360a9; continue;
 }
 0x12036103 => {
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036115(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036115); }
 let mut pc: u32 = 0x12036115;
 loop { match pc {
 0x12036115 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x12036137; continue; }
  pc = 0x12036127; continue;
 }
 0x12036127 => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12036134); f_120362d5(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12036137; continue;
 }
 0x12036137 => {
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  if !cpu.zf { pc = 0x12036143; continue; }
  pc = 0x12036140; continue;
 }
 0x12036140 => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x12036146; continue;
 }
 0x12036143 => {
  { let v = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x12036146; continue;
 }
 0x12036146 => {
  cpu.push(0x1203614b); f_12034119(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203615c); f_12036077(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x100u32; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203617d); f_12036190(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203618b; continue; }
  pc = 0x12036184; continue;
 }
 0x12036184 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203618b); f_120340d7(cpu);
  pc = 0x1203618b; continue;
 }
 0x1203618b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036190); }
 let mut pc: u32 = 0x12036190;
 loop { match pc {
 0x12036190 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041550u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x120361ce); f_12036601(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x120361d9); f_12036601(cpu);
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x120361e4); f_12036601(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x6cu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x120361ef); f_12036601(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12036210); f_1203419e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036223); f_1203625d(cpu);
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036235(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036235); }
 let mut pc: u32 = 0x12036235;
 loop { match pc {
 0x12036235 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203623d); f_120362ab(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203623f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203623f); }
 let mut pc: u32 = 0x1203623f;
 loop { match pc {
 0x12036226 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203623f => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036251); f_12034402(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12036226; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036257(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036257); }
 let mut pc: u32 = 0x12036257;
 loop { match pc {
 0x12036257 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  f_1203625d(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203625d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203625d); }
 let mut pc: u32 = 0x1203625d;
 loop { match pc {
 0x1203625d => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x12036268); f_12036601(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6cu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x12036273); f_12036601(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x120362aa; continue; }
  pc = 0x12036281; continue;
 }
 0x12036281 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.edi)), 0x3u32); }
  if !cpu.zf { pc = 0x120362aa; continue; }
  pc = 0x12036287; continue;
 }
 0x12036287 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.edi)), 0x19930520u32); }
  if !cpu.zf { pc = 0x120362aa; continue; }
  pc = 0x12036290; continue;
 }
 0x12036290 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x120362aa; continue; }
  pc = 0x12036296; continue;
 }
 0x12036296 => {
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x120362aa; continue; }
  pc = 0x1203629c; continue;
 }
 0x1203629c => {
  cpu.push(0x120362a1); f_1203446a(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x120362a8); f_12036499(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120362aa; continue;
 }
 0x120362aa => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120362ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120362ab); }
 let mut pc: u32 = 0x120362ab;
 loop { match pc {
 0x120362ab => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x120362d2; continue; }
  pc = 0x120362b9; continue;
 }
 0x120362b9 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x120362d2; continue; }
  pc = 0x120362bf; continue;
 }
 0x120362bf => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x19930520u32); }
  if !cpu.zf { pc = 0x120362d2; continue; }
  pc = 0x120362c8; continue;
 }
 0x120362c8 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x120362d2; continue; }
  pc = 0x120362ce; continue;
 }
 0x120362ce => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120362d2 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120362d5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120362d5); }
 let mut pc: u32 = 0x120362d5;
 loop { match pc {
 0x120362d5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041568u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203647e; continue; }
  pc = 0x12036309; continue;
 }
 0x12036309 => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1203647e; continue; }
  pc = 0x12036313; continue;
 }
 0x12036313 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203647e; continue; }
  pc = 0x1203631e; continue;
 }
 0x1203631e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x8u8); }
  if cpu.zf { pc = 0x12036372; continue; }
  pc = 0x1203632e; continue;
 }
 0x1203632e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1203633b); f_1203b24e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036475; continue; }
  pc = 0x12036345; continue;
 }
 0x12036345 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203634d); f_1203b26a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036475; continue; }
  pc = 0x12036357; continue;
 }
 0x12036357 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x12036363; continue;
 }
 0x12036363 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036369); f_12036500(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1203647a; continue;
 }
 0x12036372 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x120363cc; continue; }
  pc = 0x1203637a; continue;
 }
 0x1203637a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x12036387); f_1203b24e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036475; continue; }
  pc = 0x12036391; continue;
 }
 0x12036391 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12036399); f_1203b26a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036475; continue; }
  pc = 0x120363a3; continue;
 }
 0x120363a3 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x120363af); f_1203af10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), 0x4u32); }
  if !cpu.zf { pc = 0x1203647a; continue; }
  pc = 0x120363bc; continue;
 }
 0x120363bc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203647a; continue; }
  pc = 0x120363c6; continue;
 }
 0x120363c6 => {
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x12036363; continue;
 }
 0x120363cc => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  if !cpu.zf { pc = 0x12036414; continue; }
  pc = 0x120363da; continue;
 }
 0x120363da => {
  cpu.push(0x120363df); f_1203b24e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036475; continue; }
  pc = 0x120363e9; continue;
 }
 0x120363e9 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x120363f1); f_1203b26a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036475; continue; }
  pc = 0x120363f7; continue;
 }
 0x120363f7 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x12036406); f_12036500(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203640f); f_1203af10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1203647a; continue;
 }
 0x12036414 => {
  cpu.push(0x12036419); f_1203b24e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036475; continue; }
  pc = 0x1203641f; continue;
 }
 0x1203641f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12036427); f_1203b26a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036475; continue; }
  pc = 0x1203642d; continue;
 }
 0x1203642d => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x12036435); f_1203b286(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036475; continue; }
  pc = 0x1203643a; continue;
 }
 0x1203643a => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x1203645b; continue; }
  pc = 0x1203643f; continue;
 }
 0x1203643f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x1203644d); f_12036500(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12036459); f_12034112(cpu);
  pc = 0x1203647a; continue;
 }
 0x1203645b => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x12036467); f_12036500(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12036473); f_1203410b(cpu);
  pc = 0x1203647a; continue;
 }
 0x12036475 => {
  cpu.push(0x1203647a); f_12036769(cpu);
  pc = 0x1203647a; continue;
 }
 0x1203647a => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203647e; continue;
 }
 0x1203647e => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203648d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203648d); }
 let mut pc: u32 = 0x1203648d;
 loop { match pc {
 0x1203648d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036491(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036491); }
 let mut pc: u32 = 0x12036491;
 loop { match pc {
 0x12036491 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  pc = 0x12036708; continue;
 }
 0x12036708 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041588u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036737); f_12036601(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1203675b; continue; }
  pc = 0x1203673c; continue;
 }
 0x1203673c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036748); f_12036601(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1203674b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203675b; continue;
 }
 0x1203675b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036764); f_12036764(cpu);
  f_12036764(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036499(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036499); }
 let mut pc: u32 = 0x12036499;
 loop { match pc {
 0x12036499 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041578u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120364e0; continue; }
  pc = 0x120364c5; continue;
 }
 0x120364c5 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x120364e0; continue; }
  pc = 0x120364cf; continue;
 }
 0x120364cf => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x120364dc); f_1203410b(cpu);
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120364e0; continue;
 }
 0x120364e0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120364ef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120364ef); }
 let mut pc: u32 = 0x120364ef;
 loop { match pc {
 0x120364ef => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), (cpu.eax as u8)); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120364f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120364f8); }
 let mut pc: u32 = 0x120364f8;
 loop { match pc {
 0x120364f8 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  pc = 0x12036708; continue;
 }
 0x12036708 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041588u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036737); f_12036601(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1203675b; continue; }
  pc = 0x1203673c; continue;
 }
 0x1203673c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036748); f_12036601(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1203674b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203675b; continue;
 }
 0x1203675b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036764); f_12036764(cpu);
  f_12036764(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036500); }
 let mut pc: u32 = 0x12036500;
 loop { match pc {
 0x12036500 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x12036521; continue; }
  pc = 0x12036514; continue;
 }
 0x12036514 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x12036521; continue;
 }
 0x12036521 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036530); }
 let mut pc: u32 = 0x12036530;
 loop { match pc {
 0x12036530 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  cpu.push(0x12036553); f_1203448d(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x12036557); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if !cpu.zf { pc = 0x1203656f; continue; }
  pc = 0x1203656a; continue;
 }
 0x1203656a => {
  { let v: u32 = 0x2u32; cpu.ecx = v; }
  pc = 0x1203656f; continue;
 }
 0x1203656f => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12036575); f_1203448d(cpu);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203657c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203657c); }
 let mut pc: u32 = 0x1203657c;
 loop { match pc {
 0x1203657c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12036582); f_1203807f(cpu);
  let t = cpu.r32(0x12041030u32); cpu.push(0x12036588); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x1204acd0u32, v); }
  if cpu.zf { pc = 0x120365cc; continue; }
  pc = 0x12036592; continue;
 }
 0x12036592 => {
  { let v = 0x74u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1203659b); f_1203b29e(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x120365cc; continue; }
  pc = 0x120365a3; continue;
 }
 0x120365a3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x1204acd0u32); cpu.push(v); }
  let t = cpu.r32(0x1204102cu32); cpu.push(0x120365b0); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120365cc; continue; }
  pc = 0x120365b4; continue;
 }
 0x120365b4 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120365ba); f_120365ee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  let t = cpu.r32(0x12041028u32); cpu.push(0x120365c1); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120365cc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120365d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120365d0); }
 let mut pc: u32 = 0x120365d0;
 loop { match pc {
 0x120365d0 => {
  cpu.push(0x120365d5); f_120380a8(cpu);
  { let v: u32 = cpu.r32(0x1204acd0u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x120365ed; continue; }
  pc = 0x120365df; continue;
 }
 0x120365df => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041034u32); cpu.push(0x120365e6); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x1204acd0u32), 0xffffffffu32); cpu.w32(0x1204acd0u32, v); }
  pc = 0x120365ed; continue;
 }
 0x120365ed => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120365ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120365ee); }
 let mut pc: u32 = 0x120365ee;
 loop { match pc {
 0x120365ee => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1204b4e0u32; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036601(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036601); }
 let mut pc: u32 = 0x12036601;
 loop { match pc {
 0x12036601 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x12041040u32); cpu.push(0x12036609); cpu.call(t);
  { let v = cpu.r32(0x1204acd0u32); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  let t = cpu.r32(0x1204103cu32); cpu.push(0x12036617); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1203665c; continue; }
  pc = 0x1203661d; continue;
 }
 0x1203661d => {
  { let v = 0x74u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12036626); f_1203b29e(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12036654; continue; }
  pc = 0x1203662e; continue;
 }
 0x1203662e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x1204acd0u32); cpu.push(v); }
  let t = cpu.r32(0x1204102cu32); cpu.push(0x1203663b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036654; continue; }
  pc = 0x1203663f; continue;
 }
 0x1203663f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12036645); f_120365ee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  let t = cpu.r32(0x12041028u32); cpu.push(0x1203664c); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203665c; continue;
 }
 0x12036654 => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x1203665b); f_12035850(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203665c; continue;
 }
 0x1203665c => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x12041038u32); cpu.push(0x12036663); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036668(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036668); }
 let mut pc: u32 = 0x12036668;
 loop { match pc {
 0x12036668 => {
  { let v: u32 = cpu.r32(0x1204acd0u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x12036707; continue; }
  pc = 0x12036676; continue;
 }
 0x12036676 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1203668c; continue; }
  pc = 0x1203667f; continue;
 }
 0x1203667f => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1204103cu32); cpu.push(0x12036686); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120366f8; continue; }
  pc = 0x1203668c; continue;
 }
 0x1203668c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203669a; continue; }
  pc = 0x12036693; continue;
 }
 0x12036693 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036699); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203669a; continue;
 }
 0x1203669a => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120366a8; continue; }
  pc = 0x120366a1; continue;
 }
 0x120366a1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120366a7); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120366a8; continue;
 }
 0x120366a8 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120366b6; continue; }
  pc = 0x120366af; continue;
 }
 0x120366af => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120366b5); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120366b6; continue;
 }
 0x120366b6 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120366c4; continue; }
  pc = 0x120366bd; continue;
 }
 0x120366bd => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120366c3); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120366c4; continue;
 }
 0x120366c4 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120366d2; continue; }
  pc = 0x120366cb; continue;
 }
 0x120366cb => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120366d1); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120366d2; continue;
 }
 0x120366d2 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120366e0; continue; }
  pc = 0x120366d9; continue;
 }
 0x120366d9 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120366df); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120366e0; continue;
 }
 0x120366e0 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1204b4e0u32); }
  if cpu.zf { pc = 0x120366f1; continue; }
  pc = 0x120366ea; continue;
 }
 0x120366ea => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120366f0); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120366f1; continue;
 }
 0x120366f1 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120366f7); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120366f8; continue;
 }
 0x120366f8 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x1204acd0u32); cpu.push(v); }
  let t = cpu.r32(0x1204102cu32); cpu.push(0x12036706); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12036707; continue;
 }
 0x12036707 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036750); }
 let mut pc: u32 = 0x12036750;
 loop { match pc {
 0x12036750 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036754(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036754); }
 let mut pc: u32 = 0x12036754;
 loop { match pc {
 0x12036754 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036764); f_12036764(cpu);
  f_12036764(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036764(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036764); }
 let mut pc: u32 = 0x12036764;
 loop { match pc {
 0x12036764 => {
  pc = 0x1203b32b; continue;
 }
 0x1203b32b => {
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x1203b332); f_1203a58e(cpu);
  { let v = 0x16u32; cpu.push(v); }
  cpu.push(0x1203b339); f_1203e0e0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x1203b342); f_120368cd(cpu);
  cpu.unimplemented(0x1203b342, "Int3");
  cpu.unimplemented(0x1203b343, "Int3");
  cpu.unimplemented(0x1203b344, "Int3");
  cpu.unimplemented(0x1203b345, "Int3");
  cpu.unimplemented(0x1203b346, "Int3");
  cpu.unimplemented(0x1203b347, "Int3");
  cpu.unimplemented(0x1203b348, "Int3");
  cpu.unimplemented(0x1203b349, "Int3");
  cpu.unimplemented(0x1203b34a, "Int3");
  cpu.unimplemented(0x1203b34b, "Int3");
  cpu.unimplemented(0x1203b34c, "Int3");
  cpu.unimplemented(0x1203b34d, "Int3");
  cpu.unimplemented(0x1203b34e, "Int3");
  cpu.unimplemented(0x1203b34f, "Int3");
  f_1203b350(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036769(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036769); }
 let mut pc: u32 = 0x12036769;
 loop { match pc {
 0x12036769 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120415a0u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1204acd4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120367b1; continue; }
  pc = 0x1203679b; continue;
 }
 0x1203679b => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  let t = cpu.eax; cpu.push(0x120367a4); cpu.call(t);
  pc = 0x120367ad; continue;
 }
 0x120367ad => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120367b1; continue;
 }
 0x120367b1 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x120367ba); f_120367ba(cpu);
  f_120367ba(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120367a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120367a6); }
 let mut pc: u32 = 0x120367a6;
 loop { match pc {
 0x120367a6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120367aa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120367aa); }
 let mut pc: u32 = 0x120367aa;
 loop { match pc {
 0x120367aa => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x120367ba); f_120367ba(cpu);
  f_120367ba(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120367ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120367ba); }
 let mut pc: u32 = 0x120367ba;
 loop { match pc {
 0x12036708 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041588u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036737); f_12036601(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1203675b; continue; }
  pc = 0x1203673c; continue;
 }
 0x1203673c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036748); f_12036601(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1203674b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203675b; continue;
 }
 0x1203675b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036764); f_12036764(cpu);
  f_12036764(cpu); return;
 }
 0x120367ba => {
  pc = 0x12036708; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120367c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120367c8); }
 let mut pc: u32 = 0x120367c8;
 loop { match pc {
 0x120367c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x6u32); }
  if !cpu.zf { pc = 0x12036868; continue; }
  pc = 0x120367e6; continue;
 }
 0x120367e6 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  pc = 0x120367fb; continue;
 }
 0x120367fb => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x12036861; continue; }
  pc = 0x12036800; continue;
 }
 0x12036800 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))), 0x0u32); }
  if cpu.zf { pc = 0x1203684f; continue; }
  pc = 0x1203680a; continue;
 }
 0x1203680a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x12036813); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203684f; continue; }
  pc = 0x1203681c; continue;
 }
 0x1203681c => {
  if cpu.sf { pc = 0x1203685a; continue; }
  pc = 0x1203681e; continue;
 }
 0x1203681e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12036827); f_120343c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12036834); f_12034402(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x12036845); f_12034496(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x1203684f); cpu.call(t);
  pc = 0x1203684f; continue;
 }
 0x1203684f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  pc = 0x120367fb; continue;
 }
 0x1203685a => {
  { let v: u32 = 0x0u32; cpu.eax = v; }
  pc = 0x1203687d; continue;
 }
 0x12036861 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1203687d; continue;
 }
 0x12036868 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12036874); f_12034402(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1203687d; continue;
 }
 0x1203687d => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120368a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120368a0); }
 let mut pc: u32 = 0x120368a0;
 loop { match pc {
 0x120368a0 => {
  { let v: u32 = cpu.r32(0x1204ac3cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120368ab; continue; }
  pc = 0x120368a9; continue;
 }
 0x120368a9 => {
  let t = cpu.eax; cpu.push(0x120368ab); cpu.call(t);
  pc = 0x120368ab; continue;
 }
 0x120368ab => {
  { let v = 0x1204421cu32; cpu.push(v); }
  { let v = 0x12044208u32; cpu.push(v); }
  cpu.push(0x120368ba); f_120369a4(cpu);
  { let v = 0x12044204u32; cpu.push(v); }
  { let v = 0x12044000u32; cpu.push(v); }
  cpu.push(0x120368c9); f_120369a4(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120368cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120368cd); }
 let mut pc: u32 = 0x120368cd;
 loop { match pc {
 0x120368cd => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x120368da); f_120368ed(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120368de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120368de); }
 let mut pc: u32 = 0x120368de;
 loop { match pc {
 0x120368de => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x120368e9); f_120368ed(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120368ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120368ed); }
 let mut pc: u32 = 0x120368ed;
 loop { match pc {
 0x120368ed => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x120368f3); f_12036992(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x1219e754u32), cpu.edi); }
  if !cpu.zf { pc = 0x1203690f; continue; }
  pc = 0x120368fe; continue;
 }
 0x120368fe => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x1204104cu32); cpu.push(0x12036908); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041048u32); cpu.push(0x1203690f); cpu.call(t);
  pc = 0x1203690f; continue;
 }
 0x1203690f => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1219e750u32, v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x1219e74cu32, v); }
  if !cpu.zf { pc = 0x12036963; continue; }
  pc = 0x12036927; continue;
 }
 0x12036927 => {
  { let v: u32 = cpu.r32(0x12351b30u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036952; continue; }
  pc = 0x12036930; continue;
 }
 0x12036930 => {
  { let v: u32 = cpu.r32(0x12351b2cu32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x12036951; continue; }
  pc = 0x1203693e; continue;
 }
 0x1203693e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036946; continue; }
  pc = 0x12036944; continue;
 }
 0x12036944 => {
  let t = cpu.eax; cpu.push(0x12036946); cpu.call(t);
  pc = 0x12036946; continue;
 }
 0x12036946 => {
  { let v: u32 = cpu.esi.wrapping_sub(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x12351b30u32)); }
  if !cpu.cf { pc = 0x1203693e; continue; }
  pc = 0x12036951; continue;
 }
 0x12036951 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12036952; continue;
 }
 0x12036952 => {
  { let v = 0x12044228u32; cpu.push(v); }
  { let v = 0x12044220u32; cpu.push(v); }
  cpu.push(0x12036961); f_120369a4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12036963; continue;
 }
 0x12036963 => {
  { let v = 0x12044234u32; cpu.push(v); }
  { let v = 0x1204422cu32; cpu.push(v); }
  cpu.push(0x12036972); f_120369a4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x12036980; continue; }
  pc = 0x12036979; continue;
 }
 0x12036979 => {
  cpu.push(0x1203697e); f_1203699b(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12036980 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x1219e754u32, v); }
  let t = cpu.r32(0x12041044u32); cpu.push(0x12036990); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036992(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036992); }
 let mut pc: u32 = 0x12036992;
 loop { match pc {
 0x12036992 => {
  { let v = 0xdu32; cpu.push(v); }
  cpu.push(0x12036999); f_12038114(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203699b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203699b); }
 let mut pc: u32 = 0x1203699b;
 loop { match pc {
 0x1203699b => {
  { let v = 0xdu32; cpu.push(v); }
  cpu.push(0x120369a2); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120369a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120369a4); }
 let mut pc: u32 = 0x120369a4;
 loop { match pc {
 0x120369a4 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x120369a9; continue;
 }
 0x120369a9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if !cpu.cf { pc = 0x120369bc; continue; }
  pc = 0x120369af; continue;
 }
 0x120369af => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120369b7; continue; }
  pc = 0x120369b5; continue;
 }
 0x120369b5 => {
  let t = cpu.eax; cpu.push(0x120369b7); cpu.call(t);
  pc = 0x120369b7; continue;
 }
 0x120369b7 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  pc = 0x120369a9; continue;
 }
 0x120369bc => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120369be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120369be); }
 let mut pc: u32 = 0x120369be;
 loop { match pc {
 0x120369be => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x120369d9; continue; }
  pc = 0x120369cb; continue;
 }
 0x120369cb => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x120369d3); f_12035606(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12036af1; continue;
 }
 0x120369d9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x120369ee; continue; }
  pc = 0x120369e0; continue;
 }
 0x120369e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x120369e6); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120369e7; continue;
 }
 0x120369e7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12036af1; continue;
 }
 0x120369ee => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12036ad2; continue; }
  pc = 0x120369f9; continue;
 }
 0x120369f9 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12036a00); f_12038114(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12036a06); f_12039406(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12036aa7; continue; }
  pc = 0x12036a13; continue;
 }
 0x12036a13 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1204b3f0u32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12036a5d; continue; }
  pc = 0x12036a1b; continue;
 }
 0x12036a1b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036a23); f_12039c11(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12036a2e; continue; }
  pc = 0x12036a2a; continue;
 }
 0x12036a2a => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x12036a59; continue;
 }
 0x12036a2e => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12036a34); f_1203975c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x12036a5d; continue; }
  pc = 0x12036a3b; continue;
 }
 0x12036a3b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x12036a45; continue; }
  pc = 0x12036a43; continue;
 }
 0x12036a43 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12036a45; continue;
 }
 0x12036a45 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12036a4d); f_1203b350(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12036a56); f_12039431(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x12036a59; continue;
 }
 0x12036a59 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x12036a9d; continue; }
  pc = 0x12036a5d; continue;
 }
 0x12036a5d => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x12036a64; continue; }
  pc = 0x12036a61; continue;
 }
 0x12036a61 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12036a64; continue;
 }
 0x12036a64 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041010u32); cpu.push(0x12036a79); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x12036a9d; continue; }
  pc = 0x12036a7f; continue;
 }
 0x12036a7f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x12036a89; continue; }
  pc = 0x12036a87; continue;
 }
 0x12036a87 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12036a89; continue;
 }
 0x12036a89 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12036a91); f_1203b350(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12036a9a); f_12039431(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x12036a9d; continue;
 }
 0x12036a9d => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12036aa4); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12036ace; continue;
 }
 0x12036aa7 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12036aae); f_12038175(cpu);
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12036ab6; continue; }
  pc = 0x12036ab3; continue;
 }
 0x12036ab3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12036ab6; continue;
 }
 0x12036ab6 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041050u32); cpu.push(0x12036acc); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x12036ace; continue;
 }
 0x12036ace => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x12036aef; continue; }
  pc = 0x12036ad2; continue;
 }
 0x12036ad2 => {
  { cpu.sub32(cpu.r32(0x1219e7f8u32), 0x0u32); }
  if cpu.zf { pc = 0x12036aef; continue; }
  pc = 0x12036adb; continue;
 }
 0x12036adb => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12036ae1); f_120392fc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120369ee; continue; }
  pc = 0x12036aea; continue;
 }
 0x12036aea => {
  pc = 0x120369e7; continue;
 }
 0x12036aef => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x12036af1; continue;
 }
 0x12036af1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036af6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036af6); }
 let mut pc: u32 = 0x12036af6;
 loop { match pc {
 0x12036af6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12036afe); f_12038114(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12036b08); f_12039406(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12036b1e; continue; }
  pc = 0x12036b0e; continue;
 }
 0x12036b0e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.sub32(cpu.esi, 0x9u32); cpu.esi = v; }
  cpu.push(0x12036b1b); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12036b37; continue;
 }
 0x12036b1e => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x12036b25); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041054u32); cpu.push(0x12036b35); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x12036b37; continue;
 }
 0x12036b37 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036b3b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036b3b); }
 let mut pc: u32 = 0x12036b3b;
 loop { match pc {
 0x12036b3b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.and8((cpu.eax as u8), 0x82u8); }
  if cpu.zf { pc = 0x12036c47; continue; }
  pc = 0x12036b51; continue;
 }
 0x12036b51 => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12036c47; continue; }
  pc = 0x12036b59; continue;
 }
 0x12036b59 => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x12036b73; continue; }
  pc = 0x12036b5d; continue;
 }
 0x12036b5d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x12036c47; continue; }
  pc = 0x12036b69; continue;
 }
 0x12036b69 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfeu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x12036b73; continue;
 }
 0x12036b73 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8) & 0xefu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and16((cpu.eax as u16), 0x10cu16); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x12036bad; continue; }
  pc = 0x12036b8b; continue;
 }
 0x12036b8b => {
  { cpu.sub32(cpu.esi, 0x1204aff0u32); }
  if cpu.zf { pc = 0x12036b9b; continue; }
  pc = 0x12036b93; continue;
 }
 0x12036b93 => {
  { cpu.sub32(cpu.esi, 0x1204b010u32); }
  if !cpu.zf { pc = 0x12036ba6; continue; }
  pc = 0x12036b9b; continue;
 }
 0x12036b9b => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12036ba1); f_1203b991(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12036bad; continue; }
  pc = 0x12036ba6; continue;
 }
 0x12036ba6 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12036bac); f_1203b94d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12036bad; continue;
 }
 0x12036bad => {
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x108u16); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x12036c1d; continue; }
  pc = 0x12036bb6; continue;
 }
 0x12036bb6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12036bdd; continue; }
  pc = 0x12036bcd; continue;
 }
 0x12036bcd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12036bd5); f_1203b75d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036c13; continue;
 }
 0x12036bdd => {
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x12036bfb; continue; }
  pc = 0x12036be2; continue;
 }
 0x12036be2 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  pc = 0x12036c00; continue;
 }
 0x12036bfb => {
  { let v: u32 = 0x1204b3f8u32; cpu.eax = v; }
  pc = 0x12036c00; continue;
 }
 0x12036c00 => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x20u8); }
  if cpu.zf { pc = 0x12036c13; continue; }
  pc = 0x12036c06; continue;
 }
 0x12036c06 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12036c10); f_1203b685(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x12036c13; continue;
 }
 0x12036c13 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12036c31; continue;
 }
 0x12036c1d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12036c2b); f_1203b75d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036c31; continue;
 }
 0x12036c31 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x12036c3d; continue; }
  pc = 0x12036c37; continue;
 }
 0x12036c37 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x12036c4c; continue;
 }
 0x12036c3d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x12036c4f; continue;
 }
 0x12036c47 => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x12036c4c; continue;
 }
 0x12036c4c => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x12036c4f; continue;
 }
 0x12036c4f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12036c53(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12036c53); }
 let mut pc: u32 = 0x12036c53;
 loop { match pc {
 0x12036c53 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x248u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1203736c; continue; }
  pc = 0x12036c78; continue;
 }
 0x12036c78 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x12036c87; continue;
 }
 0x12036c7f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x12036c87; continue;
 }
 0x12036c87 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x1203736c; continue; }
  pc = 0x12036c90; continue;
 }
 0x12036c90 => {
  { cpu.sub8((cpu.ebx as u8), 0x20u8); }
  if (cpu.sf != cpu.of) { pc = 0x12036ca8; continue; }
  pc = 0x12036c95; continue;
 }
 0x12036c95 => {
  { cpu.sub8((cpu.ebx as u8), 0x78u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12036ca8; continue; }
  pc = 0x12036c9a; continue;
 }
 0x12036c9a => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x12041598u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  pc = 0x12036caa; continue;
 }
 0x12036ca8 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x12036caa; continue;
 }
 0x12036caa => {
  { let v: u32 = cpu.r8(0x120415b8u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(8))) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1203735b; continue; }
  pc = 0x12036cc1; continue;
 }
 0x12036cc1 => {
  pc = cpu.r32(0x12037374u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x12036cc8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036ce3 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12036d26; continue; }
  pc = 0x12036ceb; continue;
 }
 0x12036ceb => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12036d1d; continue; }
  pc = 0x12036cf0; continue;
 }
 0x12036cf0 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x8u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12036d14; continue; }
  pc = 0x12036cf5; continue;
 }
 0x12036cf5 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x12036d0b; continue; }
  pc = 0x12036cf9; continue;
 }
 0x12036cf9 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203735b; continue; }
  pc = 0x12036d02; continue;
 }
 0x12036d02 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x8u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036d0b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x4u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036d14 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036d1d => {
  { let v: u8 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036d26 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x2u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036d2f => {
  { cpu.sub8((cpu.ebx as u8), 0x2au8); }
  if !cpu.zf { pc = 0x12036d57; continue; }
  pc = 0x12036d34; continue;
 }
 0x12036d34 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036d3d); f_12037432(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x1203735b; continue; }
  pc = 0x12036d49; continue;
 }
 0x12036d49 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x4u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x12036d4f; continue;
 }
 0x12036d4f => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036d57 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  pc = 0x12036d4f; continue;
 }
 0x12036d66 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036d6e => {
  { cpu.sub8((cpu.ebx as u8), 0x2au8); }
  if !cpu.zf { pc = 0x12036d91; continue; }
  pc = 0x12036d73; continue;
 }
 0x12036d73 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036d7c); f_12037432(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x1203735b; continue; }
  pc = 0x12036d88; continue;
 }
 0x12036d88 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036d91 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036da3 => {
  { cpu.sub8((cpu.ebx as u8), 0x49u8); }
  if cpu.zf { pc = 0x12036dd6; continue; }
  pc = 0x12036da8; continue;
 }
 0x12036da8 => {
  { cpu.sub8((cpu.ebx as u8), 0x68u8); }
  if cpu.zf { pc = 0x12036dcd; continue; }
  pc = 0x12036dad; continue;
 }
 0x12036dad => {
  { cpu.sub8((cpu.ebx as u8), 0x6cu8); }
  if cpu.zf { pc = 0x12036dc4; continue; }
  pc = 0x12036db2; continue;
 }
 0x12036db2 => {
  { cpu.sub8((cpu.ebx as u8), 0x77u8); }
  if !cpu.zf { pc = 0x1203735b; continue; }
  pc = 0x12036dbb; continue;
 }
 0x12036dbb => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036dc4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x10u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036dcd => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x20u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036dd6 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x36u8); }
  if !cpu.zf { pc = 0x12036def; continue; }
  pc = 0x12036ddb; continue;
 }
 0x12036ddb => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.edi)), 0x34u8); }
  if !cpu.zf { pc = 0x12036def; continue; }
  pc = 0x12036de1; continue;
 }
 0x12036de1 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12036def => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036df2; continue;
 }
 0x12036df2 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x12036e1e; continue; }
  pc = 0x12036e05; continue;
 }
 0x12036e05 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036e15); f_12037394(cpu);
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036e1e; continue;
 }
 0x12036e1e => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036e2e); f_12037394(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1203735b; continue;
 }
 0x12036e36 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x67u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203705e; continue; }
  pc = 0x12036e42; continue;
 }
 0x12036e42 => {
  { cpu.sub32(cpu.eax, 0x65u32); }
  if (cpu.sf == cpu.of) { pc = 0x12036ee1; continue; }
  pc = 0x12036e4b; continue;
 }
 0x12036e4b => {
  { cpu.sub32(cpu.eax, 0x58u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12036f3f; continue; }
  pc = 0x12036e54; continue;
 }
 0x12036e54 => {
  if cpu.zf { pc = 0x120370d2; continue; }
  pc = 0x12036e5a; continue;
 }
 0x12036e5a => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x43u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12036f02; continue; }
  pc = 0x12036e63; continue;
 }
 0x12036e63 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x12036ed7; continue; }
  pc = 0x12036e67; continue;
 }
 0x12036e67 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x12036ed7; continue; }
  pc = 0x12036e6b; continue;
 }
 0x12036e6b => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xcu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203725d; continue; }
  pc = 0x12036e74; continue;
 }
 0x12036e74 => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x830u16); }
  if !cpu.zf { pc = 0x12036e80; continue; }
  pc = 0x12036e7c; continue;
 }
 0x12036e7c => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036e80; continue;
 }
 0x12036e80 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x12036e8d; continue; }
  pc = 0x12036e88; continue;
 }
 0x12036e88 => {
  { let v: u32 = 0x7fffffffu32; cpu.esi = v; }
  pc = 0x12036e8d; continue;
 }
 0x12036e8d => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036e96); f_12037432(cpu);
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x810u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x120370a6; continue; }
  pc = 0x12036ea8; continue;
 }
 0x12036ea8 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x12036eb5; continue; }
  pc = 0x12036eac; continue;
 }
 0x12036eac => {
  { let v: u32 = cpu.r32(0x1204acdcu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036eb5; continue;
 }
 0x12036eb5 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x12036ebe; continue;
 }
 0x12036ebe => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1203709d; continue; }
  pc = 0x12036ec9; continue;
 }
 0x12036ec9 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x0u16); }
  if cpu.zf { pc = 0x1203709d; continue; }
  pc = 0x12036ed3; continue;
 }
 0x12036ed3 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x12036ebe; continue;
 }
 0x12036ed7 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_add(0x20u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x12036ee1; continue;
 }
 0x12036ee1 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x40u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x12036fc5; continue; }
  pc = 0x12036ef6; continue;
 }
 0x12036ef6 => {
  { let v: u32 = 0x6u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036fd3; continue;
 }
 0x12036f02 => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x830u16); }
  if !cpu.zf { pc = 0x12036f0e; continue; }
  pc = 0x12036f0a; continue;
 }
 0x12036f0a => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036f0e; continue;
 }
 0x12036f0e => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x810u16); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x12036f55; continue; }
  pc = 0x12036f1a; continue;
 }
 0x12036f1a => {
  cpu.push(0x12036f1f); f_1203744f(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036f2c); f_1203b9ba(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x12036f68; continue; }
  pc = 0x12036f36; continue;
 }
 0x12036f36 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036f68; continue;
 }
 0x12036f3f => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5au32); cpu.eax = v; }
  if cpu.zf { pc = 0x12036f76; continue; }
  pc = 0x12036f44; continue;
 }
 0x12036f44 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x9u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12036f0e; continue; }
  pc = 0x12036f49; continue;
 }
 0x12036f49 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x12037138; continue; }
  pc = 0x12036f50; continue;
 }
 0x12036f50 => {
  pc = 0x1203725d; continue;
 }
 0x12036f55 => {
  cpu.push(0x12036f5a); f_12037432(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffdb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036f68; continue;
 }
 0x12036f68 => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203725d; continue;
 }
 0x12036f76 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12036f7f); f_12037432(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12036fb7; continue; }
  pc = 0x12036f84; continue;
 }
 0x12036f84 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x12036fb7; continue; }
  pc = 0x12036f8b; continue;
 }
 0x12036f8b => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x12036fa8; continue; }
  pc = 0x12036f91; continue;
 }
 0x12036f91 => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203725d; continue;
 }
 0x12036fa8 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x1203725a; continue;
 }
 0x12036fb7 => {
  { let v: u32 = cpu.r32(0x1204acd8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x12037053; continue;
 }
 0x12036fc5 => {
  if !cpu.zf { pc = 0x12036fd3; continue; }
  pc = 0x12036fc7; continue;
 }
 0x12036fc7 => {
  { cpu.sub8((cpu.ebx as u8), 0x67u8); }
  if !cpu.zf { pc = 0x12036fd3; continue; }
  pc = 0x12036fcc; continue;
 }
 0x12036fcc => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12036fd3; continue;
 }
 0x12036fd3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1204acacu32); cpu.push(0x12037003); cpu.call(t);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0x80u32); cpu.esi = v; }
  if cpu.zf { pc = 0x12037025; continue; }
  pc = 0x12037011; continue;
 }
 0x12037011 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x12037025; continue; }
  pc = 0x12037017; continue;
 }
 0x12037017 => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1204acb8u32); cpu.push(0x12037024); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037025; continue;
 }
 0x12037025 => {
  { cpu.sub8((cpu.ebx as u8), 0x67u8); }
  if !cpu.zf { pc = 0x1203703c; continue; }
  pc = 0x1203702a; continue;
 }
 0x1203702a => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1203703c; continue; }
  pc = 0x1203702e; continue;
 }
 0x1203702e => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1204acb0u32); cpu.push(0x1203703b); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203703c; continue;
 }
 0x1203703c => {
  { cpu.sub8(cpu.r8(0xfffffdb8u32.wrapping_add(cpu.ebp)), 0x2du8); }
  if !cpu.zf { pc = 0x12037052; continue; }
  pc = 0x12037045; continue;
 }
 0x12037045 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffdb9u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037052; continue;
 }
 0x12037052 => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x12037053; continue;
 }
 0x12037053 => {
  cpu.push(0x12037058); f_12037f10(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203725a; continue;
 }
 0x1203705e => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x69u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12037138; continue; }
  pc = 0x12037067; continue;
 }
 0x12037067 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203710e; continue; }
  pc = 0x12037070; continue;
 }
 0x12037070 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x120370fb; continue; }
  pc = 0x12037077; continue;
 }
 0x12037077 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x120370cb; continue; }
  pc = 0x1203707a; continue;
 }
 0x1203707a => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12036e80; continue; }
  pc = 0x12037083; continue;
 }
 0x12037083 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1203713c; continue; }
  pc = 0x1203708b; continue;
 }
 0x1203708b => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1203725d; continue; }
  pc = 0x12037094; continue;
 }
 0x12037094 => {
  { let v: u32 = 0x27u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120370d9; continue;
 }
 0x1203709d => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  pc = 0x1203725a; continue;
 }
 0x120370a6 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x120370b3; continue; }
  pc = 0x120370aa; continue;
 }
 0x120370aa => {
  { let v: u32 = cpu.r32(0x1204acd8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120370b3; continue;
 }
 0x120370b3 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x120370b5; continue;
 }
 0x120370b5 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x120370c4; continue; }
  pc = 0x120370bc; continue;
 }
 0x120370bc => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x120370c4; continue; }
  pc = 0x120370c1; continue;
 }
 0x120370c1 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x120370b5; continue;
 }
 0x120370c4 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  pc = 0x1203725a; continue;
 }
 0x120370cb => {
  { let v: u32 = 0x8u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120370d2; continue;
 }
 0x120370d2 => {
  { let v: u32 = 0x7u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120370d9; continue;
 }
 0x120370d9 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x80u8); }
  { let v: u32 = 0x10u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x12037143; continue; }
  pc = 0x120370e6; continue;
 }
 0x120370e6 => {
  { let v: u8 = cpu.r8(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x30u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x51u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x2u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037143; continue;
 }
 0x120370fb => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x80u8); }
  { let v: u32 = 0x8u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x12037143; continue; }
  pc = 0x12037108; continue;
 }
 0x12037108 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x2u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037143; continue;
 }
 0x1203710e => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12037117); f_12037432(cpu);
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x20u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12037127; continue; }
  pc = 0x1203711e; continue;
 }
 0x1203711e => {
  { let v: u16 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203712c; continue;
 }
 0x12037127 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203712c; continue;
 }
 0x1203712c => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203735b; continue;
 }
 0x12037138 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x40u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203713c; continue;
 }
 0x1203713c => {
  { let v: u32 = 0xau32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037143; continue;
 }
 0x12037143 => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x12037155; continue; }
  pc = 0x12037149; continue;
 }
 0x12037149 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12037152); f_1203743f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037196; continue;
 }
 0x12037155 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x1203717c; continue; }
  pc = 0x1203715b; continue;
 }
 0x1203715b => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x12037171; continue; }
  pc = 0x12037165; continue;
 }
 0x12037165 => {
  cpu.push(0x1203716a); f_12037432(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x1203716e; continue;
 }
 0x1203716e => {
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  pc = 0x12037196; continue;
 }
 0x12037171 => {
  cpu.push(0x12037176); f_12037432(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  pc = 0x1203716e; continue;
 }
 0x1203717c => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x1203718e; continue; }
  pc = 0x12037186; continue;
 }
 0x12037186 => {
  cpu.push(0x1203718b); f_12037432(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203716e; continue;
 }
 0x1203718e => {
  cpu.push(0x12037193); f_12037432(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x12037196; continue;
 }
 0x12037196 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x120371b7; continue; }
  pc = 0x1203719c; continue;
 }
 0x1203719c => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x120371b7; continue; }
  pc = 0x120371a0; continue;
 }
 0x120371a0 => {
  if (cpu.sf != cpu.of) { pc = 0x120371a6; continue; }
  pc = 0x120371a2; continue;
 }
 0x120371a2 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.cf { pc = 0x120371b7; continue; }
  pc = 0x120371a6; continue;
 }
 0x120371a6 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.edx, 0x0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x120371bb; continue;
 }
 0x120371b7 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x120371bb; continue;
 }
 0x120371bb => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x120371c4; continue; }
  pc = 0x120371c1; continue;
 }
 0x120371c1 => {
  { let v: u32 = cpu.edi & 0x0u32; cpu.edi = v; }
  pc = 0x120371c4; continue;
 }
 0x120371c4 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x120371d3; continue; }
  pc = 0x120371ca; continue;
 }
 0x120371ca => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120371d7; continue;
 }
 0x120371d3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0xfffffff7u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120371d7; continue;
 }
 0x120371d7 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  if !cpu.zf { pc = 0x120371e1; continue; }
  pc = 0x120371dd; continue;
 }
 0x120371dd => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120371e1; continue;
 }
 0x120371e1 => {
  { let v: u32 = 0xffffffb7u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120371e7; continue;
 }
 0x120371e7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x120371f7; continue; }
  pc = 0x120371f1; continue;
 }
 0x120371f1 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  if cpu.zf { pc = 0x12037232; continue; }
  pc = 0x120371f7; continue;
 }
 0x120371f7 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1203720a); f_1203baf0(cpu);
  { let v = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x30u32); cpu.ebx = v; }
  { let v = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203721c); f_1203ba80(cpu);
  { cpu.sub32(cpu.ebx, 0x39u32); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037228; continue; }
  pc = 0x12037225; continue;
 }
 0x12037225 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  pc = 0x12037228; continue;
 }
 0x12037228 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x120371e7; continue;
 }
 0x12037232 => {
  { let v: u32 = 0xffffffb7u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x2u8); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1203725d; continue; }
  pc = 0x12037244; continue;
 }
 0x12037244 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x30u8); }
  if !cpu.zf { pc = 0x12037250; continue; }
  pc = 0x1203724c; continue;
 }
 0x1203724c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203725d; continue; }
  pc = 0x12037250; continue;
 }
 0x12037250 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203725a; continue;
 }
 0x1203725a => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203725d; continue;
 }
 0x1203725d => {
  { cpu.sub32(cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1203735b; continue; }
  pc = 0x12037267; continue;
 }
 0x12037267 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and8((cpu.ebx as u8), 0x40u8); }
  if cpu.zf { pc = 0x12037295; continue; }
  pc = 0x1203726f; continue;
 }
 0x1203726f => {
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1203727a; continue; }
  pc = 0x12037274; continue;
 }
 0x12037274 => {
  { let v: u8 = 0x2du8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203728e; continue;
 }
 0x1203727a => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x12037285; continue; }
  pc = 0x1203727f; continue;
 }
 0x1203727f => {
  { let v: u8 = 0x2bu8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203728e; continue;
 }
 0x12037285 => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x12037295; continue; }
  pc = 0x1203728a; continue;
 }
 0x1203728a => {
  { let v: u8 = 0x20u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203728e; continue;
 }
 0x1203728e => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037295; continue;
 }
 0x12037295 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { cpu.and8((cpu.ebx as u8), 0xcu8); }
  if !cpu.zf { pc = 0x120372b5; continue; }
  pc = 0x120372a3; continue;
 }
 0x120372a3 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x120372b2); f_120373c9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x120372b5; continue;
 }
 0x120372b5 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffeau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120372c8); f_120373fa(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x120372e7; continue; }
  pc = 0x120372d0; continue;
 }
 0x120372d0 => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x120372e7; continue; }
  pc = 0x120372d5; continue;
 }
 0x120372d5 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  cpu.push(0x120372e4); f_120373c9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x120372e7; continue;
 }
 0x120372e7 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203732e; continue; }
  pc = 0x120372ed; continue;
 }
 0x120372ed => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203732e; continue; }
  pc = 0x120372f3; continue;
 }
 0x120372f3 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x120372fc; continue;
 }
 0x120372fc => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.push(0x1203730b); f_1203b9ba(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037343; continue; }
  pc = 0x12037311; continue;
 }
 0x12037311 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12037322); f_120373fa(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x120372fc; continue; }
  pc = 0x1203732c; continue;
 }
 0x1203732c => {
  pc = 0x12037343; continue;
 }
 0x1203732e => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12037340); f_120373fa(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12037343; continue;
 }
 0x12037343 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x1203735b; continue; }
  pc = 0x12037349; continue;
 }
 0x12037349 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x12037358); f_120373c9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1203735b; continue;
 }
 0x1203735b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x12036c7f; continue; }
  pc = 0x1203736c; continue;
 }
 0x1203736c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12037374(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12037374); }
 let mut pc: u32 = 0x12037374;
 loop { match pc {
 0x12037374 => {
  cpu.unimplemented(0x12037374, "Insd");
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  cpu.unimplemented(0x12037378, "Enter");
  if cpu.ecx == 0 { pc = 0x120373ea; continue; }
  pc = 0x1203737e; continue;
 }
 0x1203737e => {
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  cpu.unimplemented(0x12037380, "Das");
  cpu.unimplemented(0x12037381, "Insd");
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  cpu.unimplemented(0x12037384, "Insw");
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  cpu.unimplemented(0x12037388, "Outsb");
  cpu.unimplemented(0x12037389, "Insd");
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3612036du32, v); }
  cpu.unimplemented(0x12037391, "Outsb");
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  f_12037394(cpu); return;
 }
 0x120373ea => {
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x83u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.r32(0xffffff8bu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.push(v); }
  cpu.call(0x120373f1); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12037394(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12037394); }
 let mut pc: u32 = 0x12037394;
 loop { match pc {
 0x12037394 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x4u32.wrapping_add(cpu.ecx))); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if cpu.sf { pc = 0x120373ad; continue; }
  pc = 0x1203739f; continue;
 }
 0x1203739f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  pc = 0x120373b8; continue;
 }
 0x120373ad => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x120373b6); f_12036b3b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120373b8; continue;
 }
 0x120373b8 => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if !cpu.zf { pc = 0x120373c5; continue; }
  pc = 0x120373c0; continue;
 }
 0x120373c0 => {
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120373c5 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120373c9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120373c9); }
 let mut pc: u32 = 0x120373c9;
 loop { match pc {
 0x120373c9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120373f7; continue; }
  pc = 0x120373d6; continue;
 }
 0x120373d6 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x120373da; continue;
 }
 0x120373da => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x120373e8); f_12037394(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x120373f7; continue; }
  pc = 0x120373f0; continue;
 }
 0x120373f0 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x120373da; continue; }
  pc = 0x120373f7; continue;
 }
 0x120373f7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120373fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120373fa); }
 let mut pc: u32 = 0x120373fa;
 loop { match pc {
 0x120373fa => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203742e; continue; }
  pc = 0x12037408; continue;
 }
 0x12037408 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x12037410; continue;
 }
 0x12037410 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203741f); f_12037394(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1203742e; continue; }
  pc = 0x12037427; continue;
 }
 0x12037427 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12037410; continue; }
  pc = 0x1203742e; continue;
 }
 0x1203742e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12037432(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12037432); }
 let mut pc: u32 = 0x12037432;
 loop { match pc {
 0x12037432 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203743f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203743f); }
 let mut pc: u32 = 0x1203743f;
 loop { match pc {
 0x1203743f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x8u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203744f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203744f); }
 let mut pc: u32 = 0x1203744f;
 loop { match pc {
 0x1203744f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203745d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203745d); }
 let mut pc: u32 = 0x1203745d;
 loop { match pc {
 0x1203745d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1c4u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x12037e63; continue; }
  pc = 0x12037482; continue;
 }
 0x12037482 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1203748c; continue;
 }
 0x12037487 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1203748c; continue;
 }
 0x1203748c => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120374a4; continue; }
  pc = 0x12037495; continue;
 }
 0x12037495 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120374a0); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120374b3; continue;
 }
 0x120374a4 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x120374b3; continue;
 }
 0x120374b3 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x120374ed; continue; }
  pc = 0x120374b7; continue;
 }
 0x120374b7 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120374c5); f_12037eea(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120374cd); f_12037ed3(cpu);
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120374d8); f_12034d30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x120374db; continue;
 }
 0x120374db => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120374ed; continue; }
  pc = 0x120374df; continue;
 }
 0x120374df => {
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120374ea); f_12034d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120374db; continue;
 }
 0x120374ed => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x25u8); }
  if !cpu.zf { pc = 0x12037dcf; continue; }
  pc = 0x120374f6; continue;
 }
 0x120374f6 => {
  { let v: u8 = cpu.r8(0xffffffcbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffcbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037524; continue;
 }
 0x12037524 => {
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037541; continue; }
  pc = 0x12037532; continue;
 }
 0x12037532 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203753d); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037550; continue;
 }
 0x12037541 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x12037550; continue;
 }
 0x12037550 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037566; continue; }
  pc = 0x12037554; continue;
 }
 0x12037554 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120375cb; continue;
 }
 0x12037566 => {
  { cpu.sub32(cpu.ebx, 0x4eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x120375a9; continue; }
  pc = 0x1203756b; continue;
 }
 0x1203756b => {
  if cpu.zf { pc = 0x120375cb; continue; }
  pc = 0x1203756d; continue;
 }
 0x1203756d => {
  { cpu.sub32(cpu.ebx, 0x2au32); }
  if cpu.zf { pc = 0x120375a4; continue; }
  pc = 0x12037572; continue;
 }
 0x12037572 => {
  { cpu.sub32(cpu.ebx, 0x46u32); }
  if cpu.zf { pc = 0x120375cb; continue; }
  pc = 0x12037577; continue;
 }
 0x12037577 => {
  { cpu.sub32(cpu.ebx, 0x49u32); }
  if cpu.zf { pc = 0x12037586; continue; }
  pc = 0x1203757c; continue;
 }
 0x1203757c => {
  { cpu.sub32(cpu.ebx, 0x4cu32); }
  if !cpu.zf { pc = 0x120375b8; continue; }
  pc = 0x12037581; continue;
 }
 0x12037581 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120375cb; continue;
 }
 0x12037586 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), 0x36u8); }
  if !cpu.zf { pc = 0x120375b8; continue; }
  pc = 0x1203758c; continue;
 }
 0x1203758c => {
  { cpu.sub8(cpu.r8(0x2u32.wrapping_add(cpu.esi)), 0x34u8); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.esi); cpu.eax = v; }
  if !cpu.zf { pc = 0x120375b8; continue; }
  pc = 0x12037595; continue;
 }
 0x12037595 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x120375cb; continue;
 }
 0x120375a4 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120375cb; continue;
 }
 0x120375a9 => {
  { cpu.sub32(cpu.ebx, 0x68u32); }
  if cpu.zf { pc = 0x120375c5; continue; }
  pc = 0x120375ae; continue;
 }
 0x120375ae => {
  { cpu.sub32(cpu.ebx, 0x6cu32); }
  if cpu.zf { pc = 0x120375bd; continue; }
  pc = 0x120375b3; continue;
 }
 0x120375b3 => {
  { cpu.sub32(cpu.ebx, 0x77u32); }
  if cpu.zf { pc = 0x120375c0; continue; }
  pc = 0x120375b8; continue;
 }
 0x120375b8 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120375cb; continue;
 }
 0x120375bd => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120375c0; continue;
 }
 0x120375c0 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120375cb; continue;
 }
 0x120375c5 => {
  { let v: u8 = cpu.dec8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120375cb; continue;
 }
 0x120375cb => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x12037524; continue; }
  pc = 0x120375d5; continue;
 }
 0x120375d5 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x120375f0; continue; }
  pc = 0x120375de; continue;
 }
 0x120375de => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120375f0; continue;
 }
 0x120375f0 => {
  { let v: u8 = cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1203760e; continue; }
  pc = 0x120375fa; continue;
 }
 0x120375fa => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x53u8); }
  if cpu.zf { pc = 0x1203760a; continue; }
  pc = 0x12037600; continue;
 }
 0x12037600 => {
  { cpu.sub8((cpu.eax as u8), 0x43u8); }
  if cpu.zf { pc = 0x1203760a; continue; }
  pc = 0x12037604; continue;
 }
 0x12037604 => {
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) | 0xffu8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203760e; continue;
 }
 0x1203760a => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203760e; continue;
 }
 0x1203760e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi | 0x20u32; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x6eu32); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x12037647; continue; }
  pc = 0x1203761f; continue;
 }
 0x1203761f => {
  { cpu.sub32(cpu.esi, 0x63u32); }
  if cpu.zf { pc = 0x12037638; continue; }
  pc = 0x12037624; continue;
 }
 0x12037624 => {
  { cpu.sub32(cpu.esi, 0x7bu32); }
  if cpu.zf { pc = 0x12037638; continue; }
  pc = 0x12037629; continue;
 }
 0x12037629 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12037635); f_12037eea(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037643; continue;
 }
 0x12037638 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12037643); f_12037eb9(cpu);
  pc = 0x12037643; continue;
 }
 0x12037643 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037647; continue;
 }
 0x12037647 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x12037657; continue; }
  pc = 0x1203764e; continue;
 }
 0x1203764e => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x12037e33; continue; }
  pc = 0x12037657; continue;
 }
 0x12037657 => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x120378be; continue; }
  pc = 0x12037660; continue;
 }
 0x12037660 => {
  if cpu.zf { pc = 0x12037b70; continue; }
  pc = 0x12037666; continue;
 }
 0x12037666 => {
  { cpu.sub32(cpu.esi, 0x63u32); }
  if cpu.zf { pc = 0x1203789b; continue; }
  pc = 0x1203766f; continue;
 }
 0x1203766f => {
  { cpu.sub32(cpu.esi, 0x64u32); }
  if cpu.zf { pc = 0x12037b70; continue; }
  pc = 0x12037678; continue;
 }
 0x12037678 => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120378e8; continue; }
  pc = 0x1203767e; continue;
 }
 0x1203767e => {
  { cpu.sub32(cpu.esi, 0x67u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120376bb; continue; }
  pc = 0x12037683; continue;
 }
 0x12037683 => {
  { cpu.sub32(cpu.esi, 0x69u32); }
  if cpu.zf { pc = 0x120376a3; continue; }
  pc = 0x12037688; continue;
 }
 0x12037688 => {
  { cpu.sub32(cpu.esi, 0x6eu32); }
  if !cpu.zf { pc = 0x120378e8; continue; }
  pc = 0x12037691; continue;
 }
 0x12037691 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x12037d9e; continue; }
  pc = 0x1203769e; continue;
 }
 0x1203769e => {
  pc = 0x12037dc4; continue;
 }
 0x120376a3 => {
  { let v = 0x64u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x120376a6; continue;
 }
 0x120376a6 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x12037930; continue; }
  pc = 0x120376b2; continue;
 }
 0x120376b2 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037935; continue;
 }
 0x120376bb => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xfffffe3cu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x120376d7; continue; }
  pc = 0x120376c9; continue;
 }
 0x120376c9 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffe3cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffe3du32.wrapping_add(cpu.ebp); cpu.esi = v; }
  pc = 0x120376dc; continue;
 }
 0x120376d7 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x120376f3; continue; }
  pc = 0x120376dc; continue;
 }
 0x120376dc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x120376eb); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x120376f6; continue;
 }
 0x120376f3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x120376f6; continue;
 }
 0x120376f6 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12037705; continue; }
  pc = 0x120376fc; continue;
 }
 0x120376fc => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x15du32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203770c; continue; }
  pc = 0x12037705; continue;
 }
 0x12037705 => {
  { let v: u32 = 0x15du32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203770c; continue;
 }
 0x1203770c => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037721; continue; }
  pc = 0x12037715; continue;
 }
 0x12037715 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203771d); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203772c; continue;
 }
 0x12037721 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1203772c; continue;
 }
 0x1203772c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037751; continue; }
  pc = 0x12037730; continue;
 }
 0x12037730 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037751; continue; }
  pc = 0x1203773a; continue;
 }
 0x1203773a => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12037749); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203770c; continue;
 }
 0x12037751 => {
  { cpu.sub8(cpu.r8(0x1204af00u32), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x120377bf; continue; }
  pc = 0x12037759; continue;
 }
 0x12037759 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120377bf; continue; }
  pc = 0x12037763; continue;
 }
 0x12037763 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203776c); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x1204af00u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1203777a; continue;
 }
 0x1203777a => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203778f; continue; }
  pc = 0x12037783; continue;
 }
 0x12037783 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203778b); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203779a; continue;
 }
 0x1203778f => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1203779a; continue;
 }
 0x1203779a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120377bf; continue; }
  pc = 0x1203779e; continue;
 }
 0x1203779e => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120377bf; continue; }
  pc = 0x120377a8; continue;
 }
 0x120377a8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x120377b7); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203777a; continue;
 }
 0x120377bf => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12037857; continue; }
  pc = 0x120377c9; continue;
 }
 0x120377c9 => {
  { cpu.sub32(cpu.ebx, 0x65u32); }
  if cpu.zf { pc = 0x120377d7; continue; }
  pc = 0x120377ce; continue;
 }
 0x120377ce => {
  { cpu.sub32(cpu.ebx, 0x45u32); }
  if !cpu.zf { pc = 0x12037857; continue; }
  pc = 0x120377d7; continue;
 }
 0x120377d7 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037857; continue; }
  pc = 0x120377e1; continue;
 }
 0x120377e1 => {
  { let v: u8 = 0x65u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x120377ee); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x120377fe; continue; }
  pc = 0x120377f9; continue;
 }
 0x120377f9 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x12037803; continue;
 }
 0x120377fe => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x12037821; continue; }
  pc = 0x12037803; continue;
 }
 0x12037803 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12037812; continue; }
  pc = 0x1203780d; continue;
 }
 0x1203780d => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037821; continue;
 }
 0x12037812 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203781b); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037821; continue;
 }
 0x12037821 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037836; continue; }
  pc = 0x1203782a; continue;
 }
 0x1203782a => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12037832); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037841; continue;
 }
 0x12037836 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x12037841; continue;
 }
 0x12037841 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037857; continue; }
  pc = 0x12037845; continue;
 }
 0x12037845 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037857; continue; }
  pc = 0x1203784f; continue;
 }
 0x1203784f => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x12037812; continue;
 }
 0x12037857 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12037861); f_12037ed3(cpu);
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12037e63; continue; }
  pc = 0x1203786d; continue;
 }
 0x1203786d => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12037dc4; continue; }
  pc = 0x12037877; continue;
 }
 0x12037877 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffe3cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1204acb4u32); cpu.push(0x12037893); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x12037dc4; continue;
 }
 0x1203789b => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x120378aa; continue; }
  pc = 0x120378a0; continue;
 }
 0x120378a0 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120378aa; continue;
 }
 0x120378aa => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120378b4; continue; }
  pc = 0x120378b0; continue;
 }
 0x120378b0 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x120378b4; continue;
 }
 0x120378b4 => {
  { let v: u32 = 0x1204ace8u32; cpu.edi = v; }
  pc = 0x120379c9; continue;
 }
 0x120378be => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x70u32); cpu.eax = v; }
  if cpu.zf { pc = 0x12037b6c; continue; }
  pc = 0x120378c9; continue;
 }
 0x120378c9 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x120379ba; continue; }
  pc = 0x120378d2; continue;
 }
 0x120378d2 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x12037b70; continue; }
  pc = 0x120378da; continue;
 }
 0x120378da => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x120376a6; continue; }
  pc = 0x120378e3; continue;
 }
 0x120378e3 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203790c; continue; }
  pc = 0x120378e8; continue;
 }
 0x120378e8 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x12037e33; continue; }
  pc = 0x120378f4; continue;
 }
 0x120378f4 => {
  { let v: u8 = cpu.dec8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12037dc4; continue; }
  pc = 0x12037901; continue;
 }
 0x12037901 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037dc4; continue;
 }
 0x1203790c => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037916; continue; }
  pc = 0x12037912; continue;
 }
 0x12037912 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037916; continue;
 }
 0x12037916 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x5eu8); }
  if !cpu.zf { pc = 0x120379cd; continue; }
  pc = 0x12037926; continue;
 }
 0x12037926 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x120379c9; continue;
 }
 0x12037930 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x12037957; continue; }
  pc = 0x12037935; continue;
 }
 0x12037935 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x12037946; continue; }
  pc = 0x1203793a; continue;
 }
 0x1203793a => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12037946; continue; }
  pc = 0x12037940; continue;
 }
 0x12037940 => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037957; continue;
 }
 0x12037946 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12037951); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037957; continue;
 }
 0x12037957 => {
  { cpu.sub32(cpu.ebx, 0x30u32); }
  if !cpu.zf { pc = 0x12037ba5; continue; }
  pc = 0x12037960; continue;
 }
 0x12037960 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1203796b); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub8((cpu.ebx as u8), 0x78u8); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x120379a5; continue; }
  pc = 0x12037976; continue;
 }
 0x12037976 => {
  { cpu.sub8((cpu.ebx as u8), 0x58u8); }
  if cpu.zf { pc = 0x120379a5; continue; }
  pc = 0x1203797b; continue;
 }
 0x1203797b => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1203798f; continue; }
  pc = 0x12037987; continue;
 }
 0x12037987 => {
  { let v = 0x6fu32; cpu.push(v); }
  pc = 0x12037989; continue;
 }
 0x12037989 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12037ba5; continue;
 }
 0x1203798f => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203799b); f_12037ed3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x12037ba2; continue;
 }
 0x120379a5 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x120379b0); f_12037eb9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x78u32; cpu.push(v); }
  pc = 0x12037989; continue;
 }
 0x120379ba => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120379c4; continue; }
  pc = 0x120379c0; continue;
 }
 0x120379c0 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x120379c4; continue;
 }
 0x120379c4 => {
  { let v: u32 = 0x1204ace0u32; cpu.edi = v; }
  pc = 0x120379c9; continue;
 }
 0x120379c9 => {
  { let v: u8 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebp)) | 0xffu8; cpu.w8(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120379cd; continue;
 }
 0x120379cd => {
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120379da); f_1203aeb0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x7bu32); }
  if !cpu.zf { pc = 0x120379f1; continue; }
  pc = 0x120379e3; continue;
 }
 0x120379e3 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x5du8); }
  if !cpu.zf { pc = 0x120379f1; continue; }
  pc = 0x120379e8; continue;
 }
 0x120379e8 => {
  { let v: u8 = 0x5du8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = 0x20u8; cpu.w8(0xffffffa7u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120379f4; continue;
 }
 0x120379f1 => {
  { let v: u8 = cpu.r8(0xffffffcbu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x120379f4; continue;
 }
 0x120379f4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x5du8); }
  if cpu.zf { pc = 0x12037a59; continue; }
  pc = 0x120379fa; continue;
 }
 0x120379fa => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x2du8); }
  if !cpu.zf { pc = 0x12037a40; continue; }
  pc = 0x120379ff; continue;
 }
 0x120379ff => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x12037a40; continue; }
  pc = 0x12037a03; continue;
 }
 0x12037a03 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x5du8); }
  if cpu.zf { pc = 0x12037a40; continue; }
  pc = 0x12037a0a; continue;
 }
 0x12037a0a => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.edx as u8), (cpu.ecx as u8)); }
  if !cpu.cf { pc = 0x12037a13; continue; }
  pc = 0x12037a0f; continue;
 }
 0x12037a0f => {
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x12037a17; continue;
 }
 0x12037a13 => {
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x12037a17; continue;
 }
 0x12037a17 => {
  { cpu.sub8((cpu.edx as u8), (cpu.eax as u8)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12037a3c; continue; }
  pc = 0x12037a1b; continue;
 }
 0x12037a1b => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x12037a24; continue;
 }
 0x12037a24 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { pc = 0x12037a24; continue; }
  pc = 0x12037a3c; continue;
 }
 0x12037a3c => {
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x120379f4; continue;
 }
 0x12037a40 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x120379f4; continue;
 }
 0x12037a59 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x0u8); }
  if cpu.zf { pc = 0x12037e63; continue; }
  pc = 0x12037a62; continue;
 }
 0x12037a62 => {
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x7bu32); }
  if !cpu.zf { pc = 0x12037a6b; continue; }
  pc = 0x12037a68; continue;
 }
 0x12037a68 => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037a6b; continue;
 }
 0x12037a6b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12037a80); f_12037ed3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037a82; continue;
 }
 0x12037a82 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12037a96; continue; }
  pc = 0x12037a88; continue;
 }
 0x12037a88 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037b32; continue; }
  pc = 0x12037a96; continue;
 }
 0x12037a96 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12037a9f); f_12037eb9(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x12037b26; continue; }
  pc = 0x12037aa8; continue;
 }
 0x12037aa8 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0xffffff9cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ecx.wrapping_mul(1))) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ebx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x12037b26; continue; }
  pc = 0x12037ac6; continue;
 }
 0x12037ac6 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12037b1e; continue; }
  pc = 0x12037acc; continue;
 }
 0x12037acc => {
  { cpu.sub8(cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x12037b13; continue; }
  pc = 0x12037ad2; continue;
 }
 0x12037ad2 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x12037af2; continue; }
  pc = 0x12037ae5; continue;
 }
 0x12037ae5 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12037aee); f_12037eb9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037af2; continue;
 }
 0x12037af2 => {
  { let v = cpu.r32(0x1204aefcu32); cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc2u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12037b05); f_1203bb65(cpu);
  { let v: u16 = cpu.r16(0xffffffc2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x12037b16; continue;
 }
 0x12037b13 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x12037b16; continue;
 }
 0x12037b16 => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037a82; continue;
 }
 0x12037b1e => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037a82; continue;
 }
 0x12037b26 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12037b30); f_12037ed3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037b32; continue;
 }
 0x12037b32 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x12037e63; continue; }
  pc = 0x12037b3b; continue;
 }
 0x12037b3b => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12037dc4; continue; }
  pc = 0x12037b45; continue;
 }
 0x12037b45 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x63u32); }
  if cpu.zf { pc = 0x12037dc4; continue; }
  pc = 0x12037b52; continue;
 }
 0x12037b52 => {
  { cpu.sub8(cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x12037b64; continue; }
  pc = 0x12037b5b; continue;
 }
 0x12037b5b => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12037dc4; continue;
 }
 0x12037b64 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12037dc4; continue;
 }
 0x12037b6c => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037b70; continue;
 }
 0x12037b70 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x12037b7e; continue; }
  pc = 0x12037b78; continue;
 }
 0x12037b78 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037b83; continue;
 }
 0x12037b7e => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x12037ba5; continue; }
  pc = 0x12037b83; continue;
 }
 0x12037b83 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x12037b94; continue; }
  pc = 0x12037b88; continue;
 }
 0x12037b88 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12037b94; continue; }
  pc = 0x12037b8e; continue;
 }
 0x12037b8e => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037ba5; continue;
 }
 0x12037b94 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12037b9f); f_12037eb9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x12037ba2; continue;
 }
 0x12037ba2 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037ba5; continue;
 }
 0x12037ba5 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12037cbe; continue; }
  pc = 0x12037baf; continue;
 }
 0x12037baf => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12037c9c; continue; }
  pc = 0x12037bb9; continue;
 }
 0x12037bb9 => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  if !cpu.zf { pc = 0x12037c0d; continue; }
  pc = 0x12037bbe; continue;
 }
 0x12037bbe => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037bd6; continue; }
  pc = 0x12037bc7; continue;
 }
 0x12037bc7 => {
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12037bd2); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037be3; continue;
 }
 0x12037bd6 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  pc = 0x12037be3; continue;
 }
 0x12037be3 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037c8e; continue; }
  pc = 0x12037beb; continue;
 }
 0x12037beb => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.push(0x12037bf9); f_1203bc90(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12037c05); f_12037e82(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037c60; continue;
 }
 0x12037c0d => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037c22; continue; }
  pc = 0x12037c16; continue;
 }
 0x12037c16 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12037c1e); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037c2d; continue;
 }
 0x12037c22 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x12037c2d; continue;
 }
 0x12037c2d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037c8e; continue; }
  pc = 0x12037c31; continue;
 }
 0x12037c31 => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if !cpu.zf { pc = 0x12037c4b; continue; }
  pc = 0x12037c36; continue;
 }
 0x12037c36 => {
  { cpu.sub32(cpu.ebx, 0x38u32); }
  if (cpu.sf == cpu.of) { pc = 0x12037c8e; continue; }
  pc = 0x12037c3b; continue;
 }
 0x12037c3b => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.push(0x12037c49); f_1203bc90(cpu);
  pc = 0x12037c5a; continue;
 }
 0x12037c4b => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12037c5a); f_12038280(cpu);
  pc = 0x12037c5a; continue;
 }
 0x12037c5a => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037c60; continue;
 }
 0x12037c60 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.add32(cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)), cpu.eax); cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edx); cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12037c78; continue; }
  pc = 0x12037c73; continue;
 }
 0x12037c73 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x12037c9c; continue; }
  pc = 0x12037c78; continue;
 }
 0x12037c78 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12037c83); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037bb9; continue;
 }
 0x12037c8e => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12037c9a); f_12037ed3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037c9c; continue;
 }
 0x12037c9c => {
  { cpu.sub8(cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x12037d82; continue; }
  pc = 0x12037ca6; continue;
 }
 0x12037ca6 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037d82; continue;
 }
 0x12037cbe => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12037d7a; continue; }
  pc = 0x12037cc8; continue;
 }
 0x12037cc8 => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  if cpu.zf { pc = 0x12037d0c; continue; }
  pc = 0x12037ccd; continue;
 }
 0x12037ccd => {
  { cpu.sub32(cpu.esi, 0x70u32); }
  if cpu.zf { pc = 0x12037d0c; continue; }
  pc = 0x12037cd2; continue;
 }
 0x12037cd2 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037ce7; continue; }
  pc = 0x12037cdb; continue;
 }
 0x12037cdb => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12037ce3); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037cf2; continue;
 }
 0x12037ce7 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x12037cf2; continue;
 }
 0x12037cf2 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037d6c; continue; }
  pc = 0x12037cf6; continue;
 }
 0x12037cf6 => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if !cpu.zf { pc = 0x12037d05; continue; }
  pc = 0x12037cfb; continue;
 }
 0x12037cfb => {
  { cpu.sub32(cpu.ebx, 0x38u32); }
  if (cpu.sf == cpu.of) { pc = 0x12037d6c; continue; }
  pc = 0x12037d00; continue;
 }
 0x12037d00 => {
  { let v: u32 = cpu.shl32(cpu.edi, 3u32); cpu.edi = v; }
  pc = 0x12037d44; continue;
 }
 0x12037d05 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 1u32); cpu.edi = v; }
  pc = 0x12037d44; continue;
 }
 0x12037d0c => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037d24; continue; }
  pc = 0x12037d15; continue;
 }
 0x12037d15 => {
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12037d20); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037d31; continue;
 }
 0x12037d24 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  pc = 0x12037d31; continue;
 }
 0x12037d31 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12037d6c; continue; }
  pc = 0x12037d35; continue;
 }
 0x12037d35 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 4u32); cpu.edi = v; }
  cpu.push(0x12037d3e); f_12037e82(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037d44; continue;
 }
 0x12037d44 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edi = v; }
  if cpu.zf { pc = 0x12037d56; continue; }
  pc = 0x12037d51; continue;
 }
 0x12037d51 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x12037d7a; continue; }
  pc = 0x12037d56; continue;
 }
 0x12037d56 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12037d61); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037cc8; continue;
 }
 0x12037d6c => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12037d78); f_12037ed3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037d7a; continue;
 }
 0x12037d7a => {
  { cpu.sub8(cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x12037d82; continue; }
  pc = 0x12037d80; continue;
 }
 0x12037d80 => {
  { let v: u32 = cpu.neg32(cpu.edi); cpu.edi = v; }
  pc = 0x12037d82; continue;
 }
 0x12037d82 => {
  { cpu.sub32(cpu.esi, 0x46u32); }
  if !cpu.zf { pc = 0x12037d8b; continue; }
  pc = 0x12037d87; continue;
 }
 0x12037d87 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037d8b; continue;
 }
 0x12037d8b => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12037e63; continue; }
  pc = 0x12037d95; continue;
 }
 0x12037d95 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12037dc4; continue; }
  pc = 0x12037d9b; continue;
 }
 0x12037d9b => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037d9e; continue;
 }
 0x12037d9e => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x12037db4; continue; }
  pc = 0x12037da4; continue;
 }
 0x12037da4 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x12037dc4; continue;
 }
 0x12037db4 => {
  { cpu.sub8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x12037dc1; continue; }
  pc = 0x12037dbd; continue;
 }
 0x12037dbd => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12037dc4; continue;
 }
 0x12037dc1 => {
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12037dc4; continue;
 }
 0x12037dc4 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x12037e11; continue;
 }
 0x12037dcf => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12037dd8); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x12037e3e; continue; }
  pc = 0x12037de9; continue;
 }
 0x12037de9 => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x12037e11; continue; }
  pc = 0x12037df9; continue;
 }
 0x12037df9 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12037e02); f_12037eb9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x12037e4c; continue; }
  pc = 0x12037e0e; continue;
 }
 0x12037e0e => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037e11; continue;
 }
 0x12037e11 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x12037e27; continue; }
  pc = 0x12037e17; continue;
 }
 0x12037e17 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x25u8); }
  if !cpu.zf { pc = 0x12037e69; continue; }
  pc = 0x12037e1c; continue;
 }
 0x12037e1c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x6eu8); }
  if !cpu.zf { pc = 0x12037e69; continue; }
  pc = 0x12037e25; continue;
 }
 0x12037e25 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x12037e27; continue;
 }
 0x12037e27 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x12037487; continue; }
  pc = 0x12037e31; continue;
 }
 0x12037e31 => {
  pc = 0x12037e63; continue;
 }
 0x12037e33 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x12037e43; continue;
 }
 0x12037e3e => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x12037e43; continue;
 }
 0x12037e43 => {
  cpu.push(0x12037e48); f_12037ed3(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037e63; continue;
 }
 0x12037e4c => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12037e56); f_12037ed3(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12037e60); f_12037ed3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12037e63; continue;
 }
 0x12037e63 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x12037e7a; continue; }
  pc = 0x12037e69; continue;
 }
 0x12037e69 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12037e7d; continue; }
  pc = 0x12037e70; continue;
 }
 0x12037e70 => {
  { cpu.sub8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp)), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x12037e7d; continue; }
  pc = 0x12037e75; continue;
 }
 0x12037e75 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x12037e7d; continue;
 }
 0x12037e7a => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x12037e7d; continue;
 }
 0x12037e7d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12037e82(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12037e82); }
 let mut pc: u32 = 0x12037e82;
 loop { match pc {
 0x12037e82 => {
  { cpu.sub32(cpu.r32(0x1204aefcu32), 0x1u32); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12037e9c; continue; }
  pc = 0x12037e8c; continue;
 }
 0x12037e8c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12037e98); f_1203800a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037eab; continue;
 }
 0x12037e9c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x12037eab; continue;
 }
 0x12037eab => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12037eb5; continue; }
  pc = 0x12037eaf; continue;
 }
 0x12037eaf => {
  { let v: u32 = cpu.esi & 0xffffffdfu32; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0x7u32); cpu.esi = v; }
  pc = 0x12037eb5; continue;
 }
 0x12037eb5 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12037eb9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12037eb9); }
 let mut pc: u32 = 0x12037eb9;
 loop { match pc {
 0x12037eb9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x4u32.wrapping_add(cpu.edx))); cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  if cpu.sf { pc = 0x12037ecb; continue; }
  pc = 0x12037ec2; continue;
 }
 0x12037ec2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12037ecb => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12037ed1); f_1203bcaf(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12037ed3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12037ed3); }
 let mut pc: u32 = 0x12037ed3;
 loop { match pc {
 0x12037ed3 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x12037ee9; continue; }
  pc = 0x12037eda; continue;
 }
 0x12037eda => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x12037ee7); f_1203bd8b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12037ee9; continue;
 }
 0x12037ee9 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12037eea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12037eea); }
 let mut pc: u32 = 0x12037eea;
 loop { match pc {
 0x12037eea => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x12037ef0; continue;
 }
 0x12037ef0 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x12037efb); f_12037eb9(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12037f03); f_12034d30(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12037ef0; continue; }
  pc = 0x12037f09; continue;
 }
 0x12037f09 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12037f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12037f10); }
 let mut pc: u32 = 0x12037f10;
 loop { match pc {
 0x12037f10 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x12037f30; continue; }
  pc = 0x12037f1c; continue;
 }
 0x12037f1c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12037f63; continue; }
  pc = 0x12037f23; continue;
 }
 0x12037f23 => {
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x12037f1c; continue; }
  pc = 0x12037f2b; continue;
 }
 0x12037f2b => {
  { let v: u32 = cpu.eax.wrapping_add(0x0u32); cpu.eax = v; }
  pc = 0x12037f30; continue;
 }
 0x12037f30 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x12037f30; continue; }
  pc = 0x12037f48; continue;
 }
 0x12037f48 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x12037f81; continue; }
  pc = 0x12037f4f; continue;
 }
 0x12037f4f => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x12037f77; continue; }
  pc = 0x12037f53; continue;
 }
 0x12037f53 => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x12037f6d; continue; }
  pc = 0x12037f5a; continue;
 }
 0x12037f5a => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x12037f63; continue; }
  pc = 0x12037f61; continue;
 }
 0x12037f61 => {
  pc = 0x12037f30; continue;
 }
 0x12037f63 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12037f6d => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12037f77 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12037f81 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12037f8b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12037f8b); }
 let mut pc: u32 = 0x12037f8b;
 loop { match pc {
 0x12037f8b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12037fac); f_1203bdf9(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x12037fc3; continue; }
  pc = 0x12037fb6; continue;
 }
 0x12037fb6 => {
  { let v: u32 = 0x200u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12037ff1; continue;
 }
 0x12037fc3 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12037fd0); f_1203abad(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12037fdc; continue; }
  pc = 0x12037fd7; continue;
 }
 0x12037fd7 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x12037fe1; continue; }
  pc = 0x12037fdc; continue;
 }
 0x12037fdc => {
  { let v: u32 = 0x80u32; cpu.edi = v; }
  pc = 0x12037fe1; continue;
 }
 0x12037fe1 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x12037feb; continue; }
  pc = 0x12037fe6; continue;
 }
 0x12037fe6 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x12037ff1; continue; }
  pc = 0x12037feb; continue;
 }
 0x12037feb => {
  { let v: u32 = cpu.edi | 0x100u32; cpu.edi = v; }
  pc = 0x12037ff1; continue;
 }
 0x12037ff1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203800a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203800a); }
 let mut pc: u32 = 0x1203800a;
 loop { match pc {
 0x1203800a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12038028; continue; }
  pc = 0x1203801c; continue;
 }
 0x1203801c => {
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))) as u32; cpu.eax = v; }
  pc = 0x1203807a; continue;
 }
 0x12038028 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1204acf0u32); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ecx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(2))), 0x80u8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x1203804d; continue; }
  pc = 0x1203803f; continue;
 }
 0x1203803f => {
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x12038056; continue;
 }
 0x1203804d => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x12038056; continue;
 }
 0x12038056 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0xau32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1203806d); f_1203c2ca(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12038076; continue; }
  pc = 0x12038074; continue;
 }
 0x12038074 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038076 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x1203807a; continue;
 }
 0x1203807a => {
  { let v: u32 = cpu.and32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203807f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203807f); }
 let mut pc: u32 = 0x1203807f;
 loop { match pc {
 0x1203807f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x12041058u32); cpu.esi = v; }
  { let v = cpu.r32(0x1204af4cu32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1203808e); cpu.call(t);
  { let v = cpu.r32(0x1204af3cu32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x12038096); cpu.call(t);
  { let v = cpu.r32(0x1204af2cu32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1203809e); cpu.call(t);
  { let v = cpu.r32(0x1204af0cu32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x120380a6); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120380a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120380a8); }
 let mut pc: u32 = 0x120380a8;
 loop { match pc {
 0x120380a8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1204105cu32); cpu.edi = v; }
  { let v: u32 = 0x1204af08u32; cpu.esi = v; }
  pc = 0x120380b5; continue;
 }
 0x120380b5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120380e6; continue; }
  pc = 0x120380bb; continue;
 }
 0x120380bb => {
  { cpu.sub32(cpu.esi, 0x1204af4cu32); }
  if cpu.zf { pc = 0x120380e6; continue; }
  pc = 0x120380c3; continue;
 }
 0x120380c3 => {
  { cpu.sub32(cpu.esi, 0x1204af3cu32); }
  if cpu.zf { pc = 0x120380e6; continue; }
  pc = 0x120380cb; continue;
 }
 0x120380cb => {
  { cpu.sub32(cpu.esi, 0x1204af2cu32); }
  if cpu.zf { pc = 0x120380e6; continue; }
  pc = 0x120380d3; continue;
 }
 0x120380d3 => {
  { cpu.sub32(cpu.esi, 0x1204af0cu32); }
  if cpu.zf { pc = 0x120380e6; continue; }
  pc = 0x120380db; continue;
 }
 0x120380db => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x120380de); cpu.call(t);
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x120380e5); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120380e6; continue;
 }
 0x120380e6 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1204afc8u32); }
  if (cpu.sf != cpu.of) { pc = 0x120380b5; continue; }
  pc = 0x120380f1; continue;
 }
 0x120380f1 => {
  { let v = cpu.r32(0x1204af2cu32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x120380f9); cpu.call(t);
  { let v = cpu.r32(0x1204af3cu32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12038101); cpu.call(t);
  { let v = cpu.r32(0x1204af4cu32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12038109); cpu.call(t);
  { let v = cpu.r32(0x1204af0cu32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12038111); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038114(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038114); }
 let mut pc: u32 = 0x12038114;
 loop { match pc {
 0x12038114 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x1204af08u32.wrapping_add(cpu.eax.wrapping_mul(4))), 0x0u32); }
  { let v: u32 = 0x1204af08u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if !cpu.zf { pc = 0x1203816a; continue; }
  pc = 0x1203812c; continue;
 }
 0x1203812c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x18u32; cpu.push(v); }
  cpu.push(0x12038134); f_12035606(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x12038143; continue; }
  pc = 0x1203813b; continue;
 }
 0x1203813b => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x12038142); f_12035850(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12038143; continue;
 }
 0x12038143 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x1203814a); f_12038114(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1203815b; continue; }
  pc = 0x12038151; continue;
 }
 0x12038151 => {
  let t = cpu.r32(0x12041058u32); cpu.push(0x12038157); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x12038161; continue;
 }
 0x1203815b => {
  cpu.push(0x12038160); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12038161; continue;
 }
 0x12038161 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x12038168); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1203816a; continue;
 }
 0x1203816a => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.r32(0x12041060u32); cpu.push(0x12038172); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038175(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038175); }
 let mut pc: u32 = 0x12038175;
 loop { match pc {
 0x12038175 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x1204af08u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.push(v); }
  let t = cpu.r32(0x12041064u32); cpu.push(0x12038188); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038190); }
 let mut pc: u32 = 0x12038190;
 loop { match pc {
 0x12038190 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x120381dc; continue; }
  pc = 0x120381a0; continue;
 }
 0x120381a0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x120381d4; continue; }
  pc = 0x120381a6; continue;
 }
 0x120381a6 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x120381d0; continue; }
  pc = 0x120381aa; continue;
 }
 0x120381aa => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x120381d4; continue; }
  pc = 0x120381af; continue;
 }
 0x120381af => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x120381d0; continue; }
  pc = 0x120381b3; continue;
 }
 0x120381b3 => {
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x2u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x120381d4; continue; }
  pc = 0x120381bb; continue;
 }
 0x120381bb => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x120381d0; continue; }
  pc = 0x120381bf; continue;
 }
 0x120381bf => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x3u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x120381d4; continue; }
  pc = 0x120381c4; continue;
 }
 0x120381c4 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if !cpu.zf { pc = 0x120381a0; continue; }
  pc = 0x120381ce; continue;
 }
 0x120381ce => {
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x120381d0; continue;
 }
 0x120381d0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120381d4 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120381dc => {
  { cpu.and32(cpu.edx, 0x1u32); }
  if cpu.zf { pc = 0x120381f8; continue; }
  pc = 0x120381e4; continue;
 }
 0x120381e4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x120381d4; continue; }
  pc = 0x120381eb; continue;
 }
 0x120381eb => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x120381d0; continue; }
  pc = 0x120381f0; continue;
 }
 0x120381f0 => {
  { cpu.and32(cpu.edx, 0x2u32); }
  if cpu.zf { pc = 0x120381a0; continue; }
  pc = 0x120381f8; continue;
 }
 0x120381f8 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x120381d4; continue; }
  pc = 0x12038202; continue;
 }
 0x12038202 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x120381d0; continue; }
  pc = 0x12038206; continue;
 }
 0x12038206 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x120381d4; continue; }
  pc = 0x1203820b; continue;
 }
 0x1203820b => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x120381d0; continue; }
  pc = 0x1203820f; continue;
 }
 0x1203820f => {
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  pc = 0x120381a0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038214(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038214); }
 let mut pc: u32 = 0x12038214;
 loop { match pc {
 0x12036708 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041588u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036737); f_12036601(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1203675b; continue; }
  pc = 0x1203673c; continue;
 }
 0x1203673c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036748); f_12036601(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1203674b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203675b; continue;
 }
 0x1203675b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x12036764); f_12036764(cpu);
  f_12036764(cpu); return;
 }
 0x12038214 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x12038237; continue; }
  pc = 0x12038223; continue;
 }
 0x12038223 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x12038237; continue; }
  pc = 0x12038229; continue;
 }
 0x12038229 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x19930520u32); }
  if !cpu.zf { pc = 0x12038237; continue; }
  pc = 0x12038232; continue;
 }
 0x12038232 => {
  pc = 0x12036708; continue;
 }
 0x12038237 => {
  { let v: u32 = cpu.r32(0x1219e7b8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12038254; continue; }
  pc = 0x12038240; continue;
 }
 0x12038240 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12038246); f_1203b286(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12038254; continue; }
  pc = 0x1203824b; continue;
 }
 0x1203824b => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x1219e7b8u32); cpu.push(0x12038252); cpu.call(t);
  pc = 0x12038256; continue;
 }
 0x12038254 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12038256; continue;
 }
 0x12038256 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203825a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203825a); }
 let mut pc: u32 = 0x1203825a;
 loop { match pc {
 0x1203825a => {
  { let v = 0x12038214u32; cpu.push(v); }
  let t = cpu.r32(0x12041068u32); cpu.push(0x12038265); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x1219e7b8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203826b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203826b); }
 let mut pc: u32 = 0x1203826b;
 loop { match pc {
 0x1203826b => {
  { let v = cpu.r32(0x1219e7b8u32); cpu.push(v); }
  let t = cpu.r32(0x12041068u32); cpu.push(0x12038277); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038280); }
 let mut pc: u32 = 0x12038280;
 loop { match pc {
 0x12038280 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12038299; continue; }
  pc = 0x12038290; continue;
 }
 0x12038290 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.mul32(v); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x12038299 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.mul32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120382b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120382b4); }
 let mut pc: u32 = 0x120382b4;
 loop { match pc {
 0x120382b4 => {
  { let v: u32 = cpu.r32(0x12351b20u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x120382c8; continue; }
  pc = 0x120382c1; continue;
 }
 0x120382c1 => {
  { let v: u32 = 0x200u32; cpu.eax = v; }
  pc = 0x120382ce; continue;
 }
 0x120382c8 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x120382d3; continue; }
  pc = 0x120382cc; continue;
 }
 0x120382cc => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x120382ce; continue;
 }
 0x120382ce => {
  { let v: u32 = cpu.eax; cpu.w32(0x12351b20u32, v); }
  pc = 0x120382d3; continue;
 }
 0x120382d3 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120382db); f_1203b29e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12350b08u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12038307; continue; }
  pc = 0x120382e6; continue;
 }
 0x120382e6 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x12351b20u32, v); }
  cpu.push(0x120382f4); f_1203b29e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12350b08u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12038307; continue; }
  pc = 0x120382ff; continue;
 }
 0x120382ff => {
  { let v = 0x1au32; cpu.push(v); }
  cpu.push(0x12038306); f_12035850(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12038307; continue;
 }
 0x12038307 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x1204afd0u32; cpu.eax = v; }
  pc = 0x1203830e; continue;
 }
 0x1203830e => {
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x1204b250u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203830e; continue; }
  pc = 0x12038324; continue;
 }
 0x12038324 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x1204afe0u32; cpu.edx = v; }
  pc = 0x1203832b; continue;
 }
 0x1203832b => {
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 5u32); cpu.esi = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1203834b; continue; }
  pc = 0x12038347; continue;
 }
 0x12038347 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203834e; continue; }
  pc = 0x1203834b; continue;
 }
 0x1203834b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1203834e; continue;
 }
 0x1203834e => {
  { let v: u32 = cpu.edx.wrapping_add(0x20u32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0x1204b040u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203832b; continue; }
  pc = 0x1203835a; continue;
 }
 0x1203835a => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203835c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203835c); }
 let mut pc: u32 = 0x1203835c;
 loop { match pc {
 0x1203835c => {
  cpu.push(0x12038361); f_12038660(cpu);
  { cpu.sub8(cpu.r8(0x1219e74cu32), 0x0u8); }
  if cpu.zf { pc = 0x1203836f; continue; }
  pc = 0x1203836a; continue;
 }
 0x1203836a => {
  pc = 0x1203c413; continue;
 }
 0x1203836f => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203c413 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  cpu.push(0x1203c41e); f_12038114(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x12351b20u32), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203c487; continue; }
  pc = 0x1203c42a; continue;
 }
 0x1203c42a => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x1203c42b; continue;
 }
 0x1203c42b => {
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203c47d; continue; }
  pc = 0x1203c43c; continue;
 }
 0x1203c43c => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x1203c44f; continue; }
  pc = 0x1203c442; continue;
 }
 0x1203c442 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203c448); f_12034c1f(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203c44f; continue; }
  pc = 0x1203c44e; continue;
 }
 0x1203c44e => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1203c44f; continue;
 }
 0x1203c44f => {
  { cpu.sub32(cpu.edi, 0x14u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203c47d; continue; }
  pc = 0x1203c454; continue;
 }
 0x1203c454 => {
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1204105cu32); cpu.push(0x1203c466); cpu.call(t);
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.push(v); }
  cpu.push(0x1203c473); f_12035692(cpu);
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x1203c47d; continue;
 }
 0x1203c47d => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x12351b20u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1203c42b; continue; }
  pc = 0x1203c486; continue;
 }
 0x1203c486 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1203c487; continue;
 }
 0x1203c487 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1203c48e); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038370); }
 let mut pc: u32 = 0x12038370;
 loop { match pc {
 0x12038370 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1204afd0u32; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x12038394; continue; }
  pc = 0x1203837d; continue;
 }
 0x1203837d => {
  { cpu.sub32(cpu.eax, 0x1204b230u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12038394; continue; }
  pc = 0x12038384; continue;
 }
 0x12038384 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12038392); f_12038114(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038394 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041060u32); cpu.push(0x1203839e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203839f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203839f); }
 let mut pc: u32 = 0x1203839f;
 loop { match pc {
 0x1203839f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (cpu.sf == cpu.of) { pc = 0x120383b3; continue; }
  pc = 0x120383a8; continue;
 }
 0x120383a8 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120383b1); f_12038114(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120383b3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041060u32); cpu.push(0x120383c1); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120383c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120383c2); }
 let mut pc: u32 = 0x120383c2;
 loop { match pc {
 0x120383c2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1204afd0u32; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x120383e6; continue; }
  pc = 0x120383cf; continue;
 }
 0x120383cf => {
  { cpu.sub32(cpu.eax, 0x1204b230u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x120383e6; continue; }
  pc = 0x120383d6; continue;
 }
 0x120383d6 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120383e4); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120383e6 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041064u32); cpu.push(0x120383f0); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120383f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120383f1); }
 let mut pc: u32 = 0x120383f1;
 loop { match pc {
 0x120383f1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (cpu.sf == cpu.of) { pc = 0x12038405; continue; }
  pc = 0x120383fa; continue;
 }
 0x120383fa => {
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12038403); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038405 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041064u32); cpu.push(0x12038413); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038414(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038414); }
 let mut pc: u32 = 0x12038414;
 loop { match pc {
 0x12038414 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x12038421); f_1203b991(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203849d; continue; }
  pc = 0x12038426; continue;
 }
 0x12038426 => {
  { cpu.sub32(cpu.esi, 0x1204aff0u32); }
  if !cpu.zf { pc = 0x12038432; continue; }
  pc = 0x1203842e; continue;
 }
 0x1203842e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1203843d; continue;
 }
 0x12038432 => {
  { cpu.sub32(cpu.esi, 0x1204b010u32); }
  if !cpu.zf { pc = 0x1203849d; continue; }
  pc = 0x1203843a; continue;
 }
 0x1203843a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203843d; continue;
 }
 0x1203843d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x1219e7bcu32)); cpu.w32(0x1219e7bcu32, v); }
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x10cu16); }
  if !cpu.zf { pc = 0x1203849d; continue; }
  pc = 0x1203844b; continue;
 }
 0x1203844b => {
  { cpu.sub32(cpu.r32(0x1219e7c0u32.wrapping_add(cpu.eax.wrapping_mul(4))), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1219e7c0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0x1000u32; cpu.ebx = v; }
  if !cpu.zf { pc = 0x12038483; continue; }
  pc = 0x12038463; continue;
 }
 0x12038463 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x12038469); f_12035606(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if !cpu.zf { pc = 0x12038483; continue; }
  pc = 0x12038470; continue;
 }
 0x12038470 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x12038490; continue;
 }
 0x12038483 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x12038490; continue;
 }
 0x12038490 => {
  { let v: u16 = cpu.or16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x1102u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203849d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120384a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120384a1); }
 let mut pc: u32 = 0x120384a1;
 loop { match pc {
 0x120384a1 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0x0u32); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x120384c9; continue; }
  pc = 0x120384a9; continue;
 }
 0x120384a9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.esi)), 0x10u8); }
  if cpu.zf { pc = 0x120384c9; continue; }
  pc = 0x120384b3; continue;
 }
 0x120384b3 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120384b9); f_12038604(cpu);
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.esi)) & 0xeeu8; cpu.w8(0xdu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120384c9; continue;
 }
 0x120384c9 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120384cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120384cb); }
 let mut pc: u32 = 0x120384cb;
 loop { match pc {
 0x120384cb => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x12350ae0u32)); }
  if !cpu.cf { pc = 0x12038510; continue; }
  pc = 0x120384d8; continue;
 }
 0x120384d8 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x12038510; continue; }
  pc = 0x120384f3; continue;
 }
 0x120384f3 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120384fa); f_1203c779(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12038500); f_12038528(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x12038508); f_1203c7d8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038510 => {
  cpu.push(0x12038515); f_1203c507(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x12038520); f_1203c510(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038528(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038528); }
 let mut pc: u32 = 0x12038528;
 loop { match pc {
 0x12038528 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12038534); f_1203c737(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12038576; continue; }
  pc = 0x1203853a; continue;
 }
 0x1203853a => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x12038544; continue; }
  pc = 0x1203853f; continue;
 }
 0x1203853f => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if !cpu.zf { pc = 0x1203855a; continue; }
  pc = 0x12038544; continue;
 }
 0x12038544 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1203854b); f_1203c737(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x12038554); f_1203c737(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12038576; continue; }
  pc = 0x1203855a; continue;
 }
 0x1203855a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12038560); f_1203c737(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1204106cu32); cpu.push(0x12038568); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12038576; continue; }
  pc = 0x1203856c; continue;
 }
 0x1203856c => {
  let t = cpu.r32(0x12041040u32); cpu.push(0x12038572); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x12038578; continue;
 }
 0x12038576 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x12038578; continue;
 }
 0x12038578 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203857e); f_1203c6b8(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x120385a6; continue; }
  pc = 0x1203859a; continue;
 }
 0x1203859a => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x120385a0); f_1203c494(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x120385a8; continue;
 }
 0x120385a6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x120385a8; continue;
 }
 0x120385a8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120385ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120385ab); }
 let mut pc: u32 = 0x120385ab;
 loop { match pc {
 0x120385ab => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x83u8); }
  if cpu.zf { pc = 0x120385d4; continue; }
  pc = 0x120385b7; continue;
 }
 0x120385b7 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x120385d4; continue; }
  pc = 0x120385bb; continue;
 }
 0x120385bb => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x120385c3); f_12035692(cpu);
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.esi)) & 0xfbf7u16; cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x120385d4; continue;
 }
 0x120385d4 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120385d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120385d6); }
 let mut pc: u32 = 0x120385d6;
 loop { match pc {
 0x120385d6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120385e1); f_12038604(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x120385eb; continue; }
  pc = 0x120385e6; continue;
 }
 0x120385e6 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120385eb => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x12038600; continue; }
  pc = 0x120385f1; continue;
 }
 0x120385f1 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x120385f9); f_1203c7fa(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038600 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038604(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038604); }
 let mut pc: u32 = 0x12038604;
 loop { match pc {
 0x12038604 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x12038651; continue; }
  pc = 0x1203861a; continue;
 }
 0x1203861a => {
  { cpu.and16((cpu.eax as u16), 0x108u16); }
  if cpu.zf { pc = 0x12038651; continue; }
  pc = 0x12038620; continue;
 }
 0x12038620 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12038651; continue; }
  pc = 0x1203862b; continue;
 }
 0x1203862b => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x12038635); f_1203b75d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x1203864a; continue; }
  pc = 0x1203863c; continue;
 }
 0x1203863c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x12038651; continue; }
  pc = 0x12038643; continue;
 }
 0x12038643 => {
  { let v: u8 = (cpu.eax as u8) & 0xfdu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x12038651; continue;
 }
 0x1203864a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  pc = 0x12038651; continue;
 }
 0x12038651 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038660); }
 let mut pc: u32 = 0x12038660;
 loop { match pc {
 0x12038660 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12038667); f_12038669(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038669(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038669); }
 let mut pc: u32 = 0x12038669;
 loop { match pc {
 0x12038669 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x12038677); f_12038114(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x12351b20u32), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120386f6; continue; }
  pc = 0x12038682; continue;
 }
 0x12038682 => {
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120386ed; continue; }
  pc = 0x1203868e; continue;
 }
 0x1203868e => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x120386ed; continue; }
  pc = 0x12038694; continue;
 }
 0x12038694 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203869b); f_1203839f(cpu);
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x83u8); }
  if cpu.zf { pc = 0x120386dd; continue; }
  pc = 0x120386ad; continue;
 }
 0x120386ad => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), 0x1u32); }
  if !cpu.zf { pc = 0x120386c3; continue; }
  pc = 0x120386b4; continue;
 }
 0x120386b4 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120386ba); f_120385d6(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x120386dd; continue; }
  pc = 0x120386c0; continue;
 }
 0x120386c0 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x120386dd; continue;
 }
 0x120386c3 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x120386dd; continue; }
  pc = 0x120386ca; continue;
 }
 0x120386ca => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x120386dd; continue; }
  pc = 0x120386cf; continue;
 }
 0x120386cf => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120386d5); f_120385d6(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120386dd; continue; }
  pc = 0x120386db; continue;
 }
 0x120386db => {
  { let v: u32 = cpu.edi | cpu.eax; cpu.edi = v; }
  pc = 0x120386dd; continue;
 }
 0x120386dd => {
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120386eb); f_120383f1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120386ed; continue;
 }
 0x120386ed => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x12351b20u32)); }
  if (cpu.sf != cpu.of) { pc = 0x12038682; continue; }
  pc = 0x120386f6; continue;
 }
 0x120386f6 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x120386fd); f_12038175(cpu);
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x1u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if cpu.zf { pc = 0x12038709; continue; }
  pc = 0x12038707; continue;
 }
 0x12038707 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x12038709; continue;
 }
 0x12038709 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203870d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203870d); }
 let mut pc: u32 = 0x1203870d;
 loop { match pc {
 0x1203870d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1219e910u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x61u8); }
  if cpu.zf { pc = 0x12038746; continue; }
  pc = 0x1203872c; continue;
 }
 0x1203872c => {
  { cpu.sub8((cpu.eax as u8), 0x72u8); }
  if cpu.zf { pc = 0x1203873f; continue; }
  pc = 0x12038730; continue;
 }
 0x12038730 => {
  { cpu.sub8((cpu.eax as u8), 0x77u8); }
  if !cpu.zf { pc = 0x1203885a; continue; }
  pc = 0x12038738; continue;
 }
 0x12038738 => {
  { let v: u32 = 0x301u32; cpu.ecx = v; }
  pc = 0x1203874b; continue;
 }
 0x1203873f => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi | 0x1u32; cpu.esi = v; }
  pc = 0x1203874e; continue;
 }
 0x12038746 => {
  { let v: u32 = 0x109u32; cpu.ecx = v; }
  pc = 0x1203874b; continue;
 }
 0x1203874b => {
  { let v: u32 = cpu.esi | 0x2u32; cpu.esi = v; }
  pc = 0x1203874e; continue;
 }
 0x1203874e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x12038751; continue;
 }
 0x12038751 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x12038840; continue; }
  pc = 0x1203875d; continue;
 }
 0x1203875d => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if cpu.zf { pc = 0x12038840; continue; }
  pc = 0x12038765; continue;
 }
 0x12038765 => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x54u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x120387df; continue; }
  pc = 0x1203876d; continue;
 }
 0x1203876d => {
  if cpu.zf { pc = 0x120387cf; continue; }
  pc = 0x1203876f; continue;
 }
 0x1203876f => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x120387b9; continue; }
  pc = 0x12038774; continue;
 }
 0x12038774 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x19u32); cpu.eax = v; }
  if cpu.zf { pc = 0x120387af; continue; }
  pc = 0x12038779; continue;
 }
 0x12038779 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xeu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203879a; continue; }
  pc = 0x1203877e; continue;
 }
 0x1203877e => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x12038831; continue; }
  pc = 0x12038785; continue;
 }
 0x12038785 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x12038831; continue; }
  pc = 0x1203878e; continue;
 }
 0x1203878e => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx | 0x20u32; cpu.ecx = v; }
  pc = 0x12038751; continue;
 }
 0x1203879a => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x12038831; continue; }
  pc = 0x120387a3; continue;
 }
 0x120387a3 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx | 0x10u32; cpu.ecx = v; }
  pc = 0x12038751; continue;
 }
 0x120387af => {
  { cpu.and8((cpu.ecx as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12038831; continue; }
  pc = 0x120387b4; continue;
 }
 0x120387b4 => {
  { let v: u32 = cpu.ecx | 0x40u32; cpu.ecx = v; }
  pc = 0x12038751; continue;
 }
 0x120387b9 => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x12038831; continue; }
  pc = 0x120387be; continue;
 }
 0x120387be => {
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0xfffffffcu32; cpu.esi = v; }
  { let v: u32 = cpu.ecx | 0x2u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi | 0x80u32; cpu.esi = v; }
  pc = 0x12038751; continue;
 }
 0x120387cf => {
  { let v: u32 = 0x1000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x12038831; continue; }
  pc = 0x120387d8; continue;
 }
 0x120387d8 => {
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  pc = 0x12038751; continue;
 }
 0x120387df => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x62u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1203882c; continue; }
  pc = 0x120387e4; continue;
 }
 0x120387e4 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x12038815; continue; }
  pc = 0x120387e7; continue;
 }
 0x120387e7 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xbu32); cpu.eax = v; }
  if cpu.zf { pc = 0x120387fe; continue; }
  pc = 0x120387ec; continue;
 }
 0x120387ec => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x6u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x12038831; continue; }
  pc = 0x120387f1; continue;
 }
 0x120387f1 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0xc0u8); }
  if !cpu.zf { pc = 0x12038831; continue; }
  pc = 0x120387f6; continue;
 }
 0x120387f6 => {
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x40u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x12038751; continue;
 }
 0x120387fe => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x12038831; continue; }
  pc = 0x12038803; continue;
 }
 0x12038803 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi & 0xffffbfffu32; cpu.esi = v; }
  pc = 0x12038751; continue;
 }
 0x12038815 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x12038831; continue; }
  pc = 0x1203881a; continue;
 }
 0x1203881a => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi | 0x4000u32; cpu.esi = v; }
  pc = 0x12038751; continue;
 }
 0x1203882c => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0xc0u8); }
  if cpu.zf { pc = 0x12038838; continue; }
  pc = 0x12038831; continue;
 }
 0x12038831 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x12038751; continue;
 }
 0x12038838 => {
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x80u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x12038751; continue;
 }
 0x12038840 => {
  { let v = 0x1a4u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x12038851); f_1203c88d(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x1203885e; continue; }
  pc = 0x1203885a; continue;
 }
 0x1203885a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12038878; continue;
 }
 0x1203885e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x1219e7bcu32)); cpu.w32(0x1219e7bcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x12038878; continue;
 }
 0x12038878 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203887d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203887d); }
 let mut pc: u32 = 0x1203887d;
 loop { match pc {
 0x1203887d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x1203888b); f_12038114(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x12351b20u32), cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12038937; continue; }
  pc = 0x1203889a; continue;
 }
 0x1203889a => {
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x120388dd; continue; }
  pc = 0x120388a6; continue;
 }
 0x120388a6 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if !cpu.zf { pc = 0x120388cd; continue; }
  pc = 0x120388ac; continue;
 }
 0x120388ac => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120388b3); f_1203839f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x120388d8; continue; }
  pc = 0x120388c4; continue;
 }
 0x120388c4 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120388cb); f_120383f1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x120388cd; continue;
 }
 0x120388cd => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x12351b20u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1203889a; continue; }
  pc = 0x120388d6; continue;
 }
 0x120388d6 => {
  pc = 0x12038937; continue;
 }
 0x120388d8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x12038921; continue;
 }
 0x120388dd => {
  { let v = 0x38u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  cpu.push(0x120388e7); f_12035606(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x12038937; continue; }
  pc = 0x120388fd; continue;
 }
 0x120388fd => {
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041058u32); cpu.push(0x12038907); cpu.call(t);
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041060u32); cpu.push(0x12038919); cpu.call(t);
  { let v: u32 = cpu.r32(0x12350b08u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  pc = 0x12038921; continue;
 }
 0x12038921 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x12038937; continue; }
  pc = 0x12038925; continue;
 }
 0x12038925 => {
  { let v: u32 = cpu.or32(cpu.r32(0x10u32.wrapping_add(cpu.edi)), 0xffffffffu32); cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.edi), v); }
  pc = 0x12038937; continue;
 }
 0x12038937 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1203893e); f_12038175(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038945(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038945); }
 let mut pc: u32 = 0x12038945;
 loop { match pc {
 0x12038945 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12041638u32; cpu.push(v); }
  { let v = 0x120367c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x1219e7f4u32), cpu.edi); }
  if !cpu.zf { pc = 0x120389bb; continue; }
  pc = 0x12038975; continue;
 }
 0x12038975 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x12041630u32; cpu.push(v); }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x1204107cu32); cpu.push(0x1203898d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12038999; continue; }
  pc = 0x12038991; continue;
 }
 0x12038991 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1219e7f4u32, v); }
  pc = 0x120389bb; continue;
 }
 0x12038999 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1204162cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x12041078u32); cpu.push(0x120389a9); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x120389b1; continue;
 }
 0x120389b1 => {
  { let v: u32 = 0x2u32; cpu.w32(0x1219e7f4u32, v); }
  pc = 0x120389bb; continue;
 }
 0x120389bb => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120389d0; continue; }
  pc = 0x120389c0; continue;
 }
 0x120389c0 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x120389cb); f_12038b69(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120389d0; continue;
 }
 0x120389d0 => {
  { let v: u32 = cpu.r32(0x1219e7f4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x120389f7; continue; }
  pc = 0x120389da; continue;
 }
 0x120389da => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041078u32); cpu.push(0x120389f2); cpu.call(t);
  pc = 0x12038ad5; continue;
 }
 0x120389f7 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038a00; continue;
 }
 0x12038a00 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x12038a0d; continue; }
  pc = 0x12038a05; continue;
 }
 0x12038a05 => {
  { let v: u32 = cpu.r32(0x1219e7ecu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12038a0d; continue;
 }
 0x12038a0d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041074u32); cpu.push(0x12038a2a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038a37; continue;
 }
 0x12038a37 => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x12038a47); f_12034880(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12038a68; continue;
 }
 0x12038a68 => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038a6d; continue;
 }
 0x12038a6d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041074u32); cpu.push(0x12038a82); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038a86; continue;
 }
 0x12038a86 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1204107cu32); cpu.push(0x12038a98); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038aa1; continue;
 }
 0x12038aa1 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x12038ae7; continue; }
  pc = 0x12038aa7; continue;
 }
 0x12038aa7 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x12038b62; continue; }
  pc = 0x12038ab0; continue;
 }
 0x12038ab0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12038ad3; continue; }
  pc = 0x12038ab5; continue;
 }
 0x12038ab5 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1204107cu32); cpu.push(0x12038acb); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12038b62; continue; }
  pc = 0x12038ad3; continue;
 }
 0x12038ad3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12038ad5; continue;
 }
 0x12038ad5 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038ae7 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x12038afb); f_12034880(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12038b1b; continue;
 }
 0x12038b1b => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038b1f; continue;
 }
 0x12038b1f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1204107cu32); cpu.push(0x12038b33); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038b37; continue;
 }
 0x12038b37 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x12038b42; continue; }
  pc = 0x12038b3e; continue;
 }
 0x12038b3e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x12038b48; continue;
 }
 0x12038b42 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x12038b48; continue;
 }
 0x12038b48 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041070u32); cpu.push(0x12038b58); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038b62; continue;
 }
 0x12038b62 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12038ad5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038a55(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038a55); }
 let mut pc: u32 = 0x12038a55;
 loop { match pc {
 0x12038a55 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038a59(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038a59); }
 let mut pc: u32 = 0x12038a59;
 loop { match pc {
 0x12038a59 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038a6d; continue;
 }
 0x12038a6d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041074u32); cpu.push(0x12038a82); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038a86; continue;
 }
 0x12038a86 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1204107cu32); cpu.push(0x12038a98); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038aa1; continue;
 }
 0x12038aa1 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x12038ae7; continue; }
  pc = 0x12038aa7; continue;
 }
 0x12038aa7 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x12038b62; continue; }
  pc = 0x12038ab0; continue;
 }
 0x12038ab0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12038ad3; continue; }
  pc = 0x12038ab5; continue;
 }
 0x12038ab5 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1204107cu32); cpu.push(0x12038acb); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12038b62; continue; }
  pc = 0x12038ad3; continue;
 }
 0x12038ad3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12038ad5; continue;
 }
 0x12038ad5 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038ae7 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x12038afb); f_12034880(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12038b1b; continue;
 }
 0x12038b1b => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038b1f; continue;
 }
 0x12038b1f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1204107cu32); cpu.push(0x12038b33); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038b37; continue;
 }
 0x12038b37 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x12038b42; continue; }
  pc = 0x12038b3e; continue;
 }
 0x12038b3e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x12038b48; continue;
 }
 0x12038b42 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x12038b48; continue;
 }
 0x12038b48 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041070u32); cpu.push(0x12038b58); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038b62; continue;
 }
 0x12038b62 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12038ad5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038b09(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038b09); }
 let mut pc: u32 = 0x12038b09;
 loop { match pc {
 0x12038b09 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038b0d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038b0d); }
 let mut pc: u32 = 0x12038b0d;
 loop { match pc {
 0x12038ad3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12038ad5; continue;
 }
 0x12038ad5 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038b0d => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038b1f; continue;
 }
 0x12038b1f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1204107cu32); cpu.push(0x12038b33); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038b37; continue;
 }
 0x12038b37 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x12038b42; continue; }
  pc = 0x12038b3e; continue;
 }
 0x12038b3e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x12038b48; continue;
 }
 0x12038b42 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x12038b48; continue;
 }
 0x12038b48 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x12041070u32); cpu.push(0x12038b58); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12038ad3; continue; }
  pc = 0x12038b62; continue;
 }
 0x12038b62 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12038ad5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038b69(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038b69); }
 let mut pc: u32 = 0x12038b69;
 loop { match pc {
 0x12038b69 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  if cpu.zf { pc = 0x12038b86; continue; }
  pc = 0x12038b79; continue;
 }
 0x12038b79 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x12038b86; continue; }
  pc = 0x12038b7e; continue;
 }
 0x12038b7e => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x12038b79; continue; }
  pc = 0x12038b86; continue;
 }
 0x12038b86 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x12038b91; continue; }
  pc = 0x12038b8c; continue;
 }
 0x12038b8c => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038b91 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038cad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038cad); }
 let mut pc: u32 = 0x12038cad;
 loop { match pc {
 0x12038cad => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038cb2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038cb2); }
 let mut pc: u32 = 0x12038cb2;
 loop { match pc {
 0x12038cb2 => {
  { let v = cpu.st(0); cpu.wf80(0xffffff62u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf80(0xffffff62u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0xffffff69u32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x12038ccf; continue; }
  pc = 0x12038cc7; continue;
 }
 0x12038cc7 => {
  { let v: u8 = 0x7u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038ccf => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0) + cpu.rf64(0x1204b374u32); cpu.set_st(0, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038d87(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038d87); }
 let mut pc: u32 = 0x12038d87;
 loop { match pc {
 0x12038d87 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12038db0); f_1203cc1a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x27fu16); }
  if cpu.zf { pc = 0x12038dc1; continue; }
  pc = 0x12038dbe; continue;
 }
 0x12038dbe => {
  { cpu.fpu_control = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); }
  pc = 0x12038dc1; continue;
 }
 0x12038dc1 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038de5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038de5); }
 let mut pc: u32 = 0x12038de5;
 loop { match pc {
 0x12038de5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x300u32; cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.edx, 0x7fu32); cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x6u32.wrapping_add(cpu.esp)); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038dfc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038dfc); }
 let mut pc: u32 = 0x12038dfc;
 loop { match pc {
 0x12038dfc => {
  { cpu.and32(cpu.eax, 0x80000u32); }
  if cpu.zf { pc = 0x12038e09; continue; }
  pc = 0x12038e03; continue;
 }
 0x12038e03 => {
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038e09 => {
  { let v = cpu.st(0) + cpu.rf64(0x12041650u32); cpu.set_st(0, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038e58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038e58); }
 let mut pc: u32 = 0x12038e58;
 loop { match pc {
 0x12038e58 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ff00000u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x12038e69; continue; }
  pc = 0x12038e68; continue;
 }
 0x12038e68 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038e69 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12038f71(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12038f71); }
 let mut pc: u32 = 0x12038f71;
 loop { match pc {
 0x12038c98 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12038f71 => {
  { let v: u8 = 0xfeu8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) ^ ((cpu.ecx >> 8) as u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.fpush(std::f64::consts::LOG2_E); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.push(0x12038f83); f_120390be(cpu);
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.and8(cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x12038fa4; continue; }
  pc = 0x12038f90; continue;
 }
 0x12038f90 => {
  { cpu.fpush(1.0); }
  { cpu.sub32(cpu.r32(0x1219e6fcu32), 0x1u32); }
  if cpu.zf { pc = 0x12038f9f; continue; }
  pc = 0x12038f9b; continue;
 }
 0x12038f9b => {
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x12038fa4; continue;
 }
 0x12038f9f => {
  cpu.push(0x12038fa4); f_1203d4e1(cpu);
  pc = 0x12038fa4; continue;
 }
 0x12038fa4 => {
  { cpu.and8((cpu.edx as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12038fab; continue; }
  pc = 0x12038fa9; continue;
 }
 0x12038fa9 => {
  { cpu.fscale(); }
  pc = 0x12038fab; continue;
 }
 0x12038fab => {
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x12038fb1; continue; }
  pc = 0x12038faf; continue;
 }
 0x12038faf => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x12038fb1; continue;
 }
 0x12038fb1 => {
  pc = 0x12038c98; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120390b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120390b1); }
 let mut pc: u32 = 0x120390b1;
 loop { match pc {
 0x12038ca6 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12039064 => {
  pc = 0x12038ca6; continue;
 }
 0x120390b1 => {
  { let v: u8 = cpu.or8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  if !cpu.zf { pc = 0x12039064; continue; }
  pc = 0x120390b5; continue;
 }
 0x120390b5 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1204b390u32); cpu.fpush(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120390be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120390be); }
 let mut pc: u32 = 0x120390be;
 loop { match pc {
 0x12038ca6 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12039070 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  {  }
  { cpu.and8(cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x12039093; continue; }
  pc = 0x12039084; continue;
 }
 0x12039084 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1204b390u32); cpu.fpush(v); }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x12039092; continue; }
  pc = 0x12039090; continue;
 }
 0x12039090 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x12039092; continue;
 }
 0x12039092 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12039093 => {
  { let v: u8 = 0x4u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12038ca6; continue;
 }
 0x120390be => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.rf80(0x1204b3aeu32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  {  }
  { cpu.and8(cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)), 0x41u8); }
  if !cpu.zf { pc = 0x12039070; continue; }
  pc = 0x120390db; continue;
 }
 0x120390db => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u8 = cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120392fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120392fc); }
 let mut pc: u32 = 0x120392fc;
 loop { match pc {
 0x120392fc => {
  { let v: u32 = cpu.r32(0x1219e7fcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12039314; continue; }
  pc = 0x12039305; continue;
 }
 0x12039305 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.eax; cpu.push(0x1203930b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12039314; continue; }
  pc = 0x12039310; continue;
 }
 0x12039310 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12039314 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12039317(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12039317); }
 let mut pc: u32 = 0x12039317;
 loop { match pc {
 0x12039317 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), cpu.eax); }
  { let v = 0x1000u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041084u32); cpu.push(0x1203932e); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x12350afcu32, v); }
  if cpu.zf { pc = 0x1203934c; continue; }
  pc = 0x12039337; continue;
 }
 0x12039337 => {
  cpu.push(0x1203933c); f_120393c8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203934f; continue; }
  pc = 0x12039340; continue;
 }
 0x12039340 => {
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041080u32); cpu.push(0x1203934c); cpu.call(t);
  pc = 0x1203934c; continue;
 }
 0x1203934c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203934f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12039353(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12039353); }
 let mut pc: u32 = 0x12039353;
 loop { match pc {
 0x12039353 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x12350af4u32), cpu.ebx); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x12041014u32); cpu.ebp = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120393a9; continue; }
  pc = 0x12039365; continue;
 }
 0x12039365 => {
  { let v: u32 = cpu.r32(0x12350af8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x12041088u32); cpu.edi = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax); cpu.esi = v; }
  pc = 0x12039375; continue;
 }
 0x12039375 => {
  { let v = 0x4000u32; cpu.push(v); }
  { let v = 0x100000u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x12039383); cpu.call(t);
  { let v = 0x8000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1203938e); cpu.call(t);
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1203939b); cpu.call(t);
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x12350af4u32)); }
  if (cpu.sf != cpu.of) { pc = 0x12039375; continue; }
  pc = 0x120393a7; continue;
 }
 0x120393a7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x120393a9; continue;
 }
 0x120393a9 => {
  { let v = cpu.r32(0x12350af8u32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x120393b9); cpu.call(t);
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041080u32); cpu.push(0x120393c5); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120393c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120393c8); }
 let mut pc: u32 = 0x120393c8;
 loop { match pc {
 0x120393c8 => {
  { let v = 0x140u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041010u32); cpu.push(0x120393db); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x12350af8u32, v); }
  if !cpu.zf { pc = 0x120393e5; continue; }
  pc = 0x120393e4; continue;
 }
 0x120393e4 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120393e5 => {
  { let v: u32 = cpu.r32(0x12350af0u32) & 0x0u32; cpu.w32(0x12350af0u32, v); }
  { let v: u32 = cpu.and32(cpu.r32(0x12350af4u32), 0x0u32); cpu.w32(0x12350af4u32, v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12350aecu32, v); }
  { let v: u32 = 0x10u32; cpu.w32(0x12350ae4u32, v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12039406(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12039406); }
 let mut pc: u32 = 0x12039406;
 loop { match pc {
 0x12039406 => {
  { let v: u32 = cpu.r32(0x12350af4u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12350af8u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  pc = 0x12039416; continue;
 }
 0x12039416 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1203942e; continue; }
  pc = 0x1203941a; continue;
 }
 0x1203941a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x100000u32); }
  if cpu.cf { pc = 0x12039430; continue; }
  pc = 0x12039429; continue;
 }
 0x12039429 => {
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  pc = 0x12039416; continue;
 }
 0x1203942e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12039430; continue;
 }
 0x12039430 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12039431(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12039431); }
 let mut pc: u32 = 0x12039431;
 loop { match pc {
 0x12039431 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffffcu32); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.esi, 15u32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x120394f7; continue; }
  pc = 0x12039478; continue;
 }
 0x12039478 => {
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x12039489; continue; }
  pc = 0x12039486; continue;
 }
 0x12039486 => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12039489; continue;
 }
 0x12039489 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)))); }
  if !cpu.zf { pc = 0x120394db; continue; }
  pc = 0x12039493; continue;
 }
 0x12039493 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x120394b7; continue; }
  pc = 0x1203949b; continue;
 }
 0x1203949b => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x120394db; continue; }
  pc = 0x120394b0; continue;
 }
 0x120394b0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x120394db; continue;
 }
 0x120394b7 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x120394db; continue; }
  pc = 0x120394d5; continue;
 }
 0x120394d5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x120394db; continue;
 }
 0x120394db => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120394f7; continue;
 }
 0x120394f7 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x12039505; continue; }
  pc = 0x12039502; continue;
 }
 0x12039502 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x12039505; continue;
 }
 0x12039505 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x120395b4; continue; }
  pc = 0x12039514; continue;
 }
 0x12039514 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x12039530; continue; }
  pc = 0x1203952b; continue;
 }
 0x1203952b => {
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x12039530; continue;
 }
 0x12039530 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x12039542; continue; }
  pc = 0x12039540; continue;
 }
 0x12039540 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x12039542; continue;
 }
 0x12039542 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x120395b1; continue; }
  pc = 0x12039546; continue;
 }
 0x12039546 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x12039599; continue; }
  pc = 0x12039551; continue;
 }
 0x12039551 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x12039575; continue; }
  pc = 0x12039559; continue;
 }
 0x12039559 => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x12039599; continue; }
  pc = 0x1203956e; continue;
 }
 0x1203956e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039599; continue;
 }
 0x12039575 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x12039599; continue; }
  pc = 0x12039593; continue;
 }
 0x12039593 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039599; continue;
 }
 0x12039599 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  pc = 0x120395b1; continue;
 }
 0x120395b1 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x120395b4; continue;
 }
 0x120395b4 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x120395c3; continue; }
  pc = 0x120395ba; continue;
 }
 0x120395ba => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1203964c; continue; }
  pc = 0x120395c3; continue;
 }
 0x120395c3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x1203964c; continue; }
  pc = 0x120395e9; continue;
 }
 0x120395e9 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x12039620; continue; }
  pc = 0x120395fb; continue;
 }
 0x120395fb => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1203960f; continue; }
  pc = 0x12039601; continue;
 }
 0x12039601 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203960f; continue;
 }
 0x1203960f => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12039649; continue;
 }
 0x12039620 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12039636; continue; }
  pc = 0x12039626; continue;
 }
 0x12039626 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039636; continue;
 }
 0x12039636 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12039649; continue;
 }
 0x12039649 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x1203964c; continue;
 }
 0x1203964c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x12039757; continue; }
  pc = 0x1203965d; continue;
 }
 0x1203965d => {
  { let v: u32 = cpu.r32(0x12350af0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12039749; continue; }
  pc = 0x1203966a; continue;
 }
 0x1203966a => {
  { let v: u32 = cpu.r32(0x12350ae8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12041088u32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 15u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.ecx = v; }
  { let v: u32 = 0x8000u32; cpu.ebx = v; }
  { let v = 0x4000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1203968a); cpu.call(t);
  { let v: u32 = cpu.r32(0x12350ae8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12350af0u32); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x12350af0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x12350ae8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) & 0x0u32; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x12350af0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.dec8(cpu.r8(0x43u32.wrapping_add(cpu.eax))); cpu.w8(0x43u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x12350af0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x43u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x120396d7; continue; }
  pc = 0x120396ce; continue;
 }
 0x120396ce => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) & 0xfffffffeu32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x12350af0u32); cpu.eax = v; }
  pc = 0x120396d7; continue;
 }
 0x120396d7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x12039749; continue; }
  pc = 0x120396dd; continue;
 }
 0x120396dd => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x120396e5); cpu.call(t);
  { let v: u32 = cpu.r32(0x12350af0u32); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041014u32); cpu.push(0x120396fb); cpu.call(t);
  { let v: u32 = cpu.r32(0x12350af4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x12350af8u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12350af0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12039724); f_1203af10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x12350af4u32)); cpu.w32(0x12350af4u32, v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x12350af0u32)); }
  if (cpu.cf || cpu.zf) { pc = 0x1203973b; continue; }
  pc = 0x12039738; continue;
 }
 0x12039738 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x14u32); cpu.eax = v; }
  pc = 0x1203973b; continue;
 }
 0x1203973b => {
  { let v: u32 = cpu.r32(0x12350af8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12350aecu32, v); }
  pc = 0x1203974c; continue;
 }
 0x12039749 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1203974c; continue;
 }
 0x1203974c => {
  { let v: u32 = cpu.eax; cpu.w32(0x12350af0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x12350ae8u32, v); }
  pc = 0x12039757; continue;
 }
 0x12039757 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203975c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203975c); }
 let mut pc: u32 = 0x1203975c;
 loop { match pc {
 0x1203975c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x12350af4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x12350af8u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x17u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffff0u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if (cpu.sf == cpu.of) { pc = 0x1203979c; continue; }
  pc = 0x1203978e; continue;
 }
 0x1203978e => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120397ac; continue;
 }
 0x1203979c => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120397ac; continue;
 }
 0x120397ac => {
  { let v: u32 = cpu.r32(0x12350aecu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x120397d3; continue; }
  pc = 0x120397ba; continue;
 }
 0x120397ba => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120397d3; continue; }
  pc = 0x120397c8; continue;
 }
 0x120397c8 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.cf { pc = 0x120397ba; continue; }
  pc = 0x120397d3; continue;
 }
 0x120397d3 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x12039851; continue; }
  pc = 0x120397d8; continue;
 }
 0x120397d8 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x120397da; continue;
 }
 0x120397da => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x120397f6; continue; }
  pc = 0x120397e1; continue;
 }
 0x120397e1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120397f4; continue; }
  pc = 0x120397ef; continue;
 }
 0x120397ef => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x120397da; continue;
 }
 0x120397f4 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x120397f6; continue;
 }
 0x120397f6 => {
  if !cpu.zf { pc = 0x12039851; continue; }
  pc = 0x120397f8; continue;
 }
 0x120397f8 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x1203980e; continue; }
  pc = 0x120397fd; continue;
 }
 0x120397fd => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x1203980b; continue; }
  pc = 0x12039803; continue;
 }
 0x12039803 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x120397f8; continue;
 }
 0x1203980b => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  pc = 0x1203980e; continue;
 }
 0x1203980e => {
  if !cpu.zf { pc = 0x12039836; continue; }
  pc = 0x12039810; continue;
 }
 0x12039810 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x12039812; continue;
 }
 0x12039812 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x12039826; continue; }
  pc = 0x12039819; continue;
 }
 0x12039819 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x12039824; continue; }
  pc = 0x1203981f; continue;
 }
 0x1203981f => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x12039812; continue;
 }
 0x12039824 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x12039826; continue;
 }
 0x12039826 => {
  if !cpu.zf { pc = 0x12039836; continue; }
  pc = 0x12039828; continue;
 }
 0x12039828 => {
  cpu.push(0x1203982d); f_12039a65(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1203984a; continue; }
  pc = 0x12039836; continue;
 }
 0x12039836 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1203983c); f_12039b16(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x12039851; continue; }
  pc = 0x1203984a; continue;
 }
 0x1203984a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12039a60; continue;
 }
 0x12039851 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x12350aecu32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x12039878; continue; }
  pc = 0x12039864; continue;
 }
 0x12039864 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120398af; continue; }
  pc = 0x12039878; continue;
 }
 0x12039878 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi & cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if !cpu.zf { pc = 0x120398ac; continue; }
  pc = 0x12039895; continue;
 }
 0x12039895 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi & cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.edi); cpu.edx = v; }
  if cpu.zf { pc = 0x12039895; continue; }
  pc = 0x120398ac; continue;
 }
 0x120398ac => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x120398af; continue;
 }
 0x120398af => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120398d8; continue; }
  pc = 0x120398cb; continue;
 }
 0x120398cb => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x120398d8; continue;
 }
 0x120398d8 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x120398e1; continue; }
  pc = 0x120398dc; continue;
 }
 0x120398dc => {
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x120398d8; continue;
 }
 0x120398e1 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120398fe; continue; }
  pc = 0x120398fb; continue;
 }
 0x120398fb => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x120398fe; continue;
 }
 0x120398fe => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x12039a13; continue; }
  pc = 0x12039906; continue;
 }
 0x12039906 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x1203996f; continue; }
  pc = 0x1203990e; continue;
 }
 0x1203990e => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if (cpu.sf == cpu.of) { pc = 0x1203993e; continue; }
  pc = 0x12039913; continue;
 }
 0x12039913 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx & cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.edi))); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  if !cpu.zf { pc = 0x1203996c; continue; }
  pc = 0x12039934; continue;
 }
 0x12039934 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1203996f; continue;
 }
 0x1203993e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.edi))); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1203996c; continue; }
  pc = 0x12039961; continue;
 }
 0x12039961 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1203996f; continue;
 }
 0x1203996c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x1203996f; continue;
 }
 0x1203996f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x12039a1f; continue; }
  pc = 0x1203998b; continue;
 }
 0x1203998b => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x12039a10; continue; }
  pc = 0x120399ac; continue;
 }
 0x120399ac => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x120399e1; continue; }
  pc = 0x120399b8; continue;
 }
 0x120399b8 => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x120399cf; continue; }
  pc = 0x120399c4; continue;
 }
 0x120399c4 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x120399cf; continue;
 }
 0x120399cf => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) | cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x12039a10; continue;
 }
 0x120399e1 => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x120399fa; continue; }
  pc = 0x120399ed; continue;
 }
 0x120399ed => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x120399fa; continue;
 }
 0x120399fa => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)) | cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x12039a10; continue;
 }
 0x12039a10 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x12039a13; continue;
 }
 0x12039a13 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x12039a22; continue; }
  pc = 0x12039a17; continue;
 }
 0x12039a17 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x12039a22; continue;
 }
 0x12039a1f => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x12039a22; continue;
 }
 0x12039a22 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x12039a58; continue; }
  pc = 0x12039a3e; continue;
 }
 0x12039a3e => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x12350af0u32)); }
  if !cpu.zf { pc = 0x12039a58; continue; }
  pc = 0x12039a46; continue;
 }
 0x12039a46 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x12350ae8u32)); }
  if !cpu.zf { pc = 0x12039a58; continue; }
  pc = 0x12039a51; continue;
 }
 0x12039a51 => {
  { let v: u32 = cpu.and32(cpu.r32(0x12350af0u32), 0x0u32); cpu.w32(0x12350af0u32, v); }
  pc = 0x12039a58; continue;
 }
 0x12039a58 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x12039a60; continue;
 }
 0x12039a60 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12039a65(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12039a65); }
 let mut pc: u32 = 0x12039a65;
 loop { match pc {
 0x12039a65 => {
  { let v: u32 = cpu.r32(0x12350af4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x12350ae4u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x12039aa8; continue; }
  pc = 0x12039a78; continue;
 }
 0x12039a78 => {
  { let v: u32 = 0x50u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x12350af8u32); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041050u32); cpu.push(0x12039a93); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x12039af8; continue; }
  pc = 0x12039a97; continue;
 }
 0x12039a97 => {
  { let v: u32 = cpu.r32(0x12350ae4u32).wrapping_add(0x10u32); cpu.w32(0x12350ae4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12350af8u32, v); }
  { let v: u32 = cpu.r32(0x12350af4u32); cpu.eax = v; }
  pc = 0x12039aa8; continue;
 }
 0x12039aa8 => {
  { let v: u32 = cpu.r32(0x12350af8u32); cpu.ecx = v; }
  { let v = 0x41c4u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  let t = cpu.r32(0x12041010u32); cpu.push(0x12039ac7); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x12039af8; continue; }
  pc = 0x12039ace; continue;
 }
 0x12039ace => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x2000u32; cpu.push(v); }
  { let v = 0x100000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x1204108cu32); cpu.push(0x12039ae1); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x12039afc; continue; }
  pc = 0x12039ae8; continue;
 }
 0x12039ae8 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x12350afcu32); cpu.push(v); }
  let t = cpu.r32(0x12041014u32); cpu.push(0x12039af8); cpu.call(t);
  pc = 0x12039af8; continue;
 }
 0x12039af8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12039b13; continue;
 }
 0x12039afc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x12350af4u32)); cpu.w32(0x12350af4u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x12039b13; continue;
 }
 0x12039b13 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12039b16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12039b16); }
 let mut pc: u32 = 0x12039b16;
 loop { match pc {
 0x12039b16 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x12039b28; continue;
 }
 0x12039b28 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x12039b31; continue; }
  pc = 0x12039b2c; continue;
 }
 0x12039b2c => {
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x12039b28; continue;
 }
 0x12039b31 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x204u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x12039b46; continue;
 }
 0x12039b46 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x12039b46; continue; }
  pc = 0x12039b52; continue;
 }
 0x12039b52 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 15u32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.edi = v; }
  { let v = 0x1000u32; cpu.push(v); }
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x1204108cu32); cpu.push(0x12039b6d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12039b79; continue; }
  pc = 0x12039b71; continue;
 }
 0x12039b71 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x12039c0c; continue;
 }
 0x12039b79 => {
  { let v: u32 = 0x7000u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12039bbf; continue; }
  pc = 0x12039b83; continue;
 }
 0x12039b83 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x12039b86; continue;
 }
 0x12039b86 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfecu32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0xfecu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffcu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xff0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xff0u32; cpu.w32(0xfe8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x1000u32); cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x12039b86; continue; }
  pc = 0x12039bbf; continue;
 }
 0x12039bbf => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1f8u32); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))) & 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.r8(0x43u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x43u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x12039bfc; continue; }
  pc = 0x12039bf9; continue;
 }
 0x12039bf9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x12039bfc; continue;
 }
 0x12039bfc => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x12039c0c; continue;
 }
 0x12039c0c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12039c11(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12039c11); }
 let mut pc: u32 = 0x12039c11;
 loop { match pc {
 0x12039c11 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x17u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 15u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.ebx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12039dbf; continue; }
  pc = 0x12039c60; continue;
 }
 0x12039c60 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x12039db8; continue; }
  pc = 0x12039c69; continue;
 }
 0x12039c69 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12039db8; continue; }
  pc = 0x12039c73; continue;
 }
 0x12039c73 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3fu32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x12039c88; continue; }
  pc = 0x12039c82; continue;
 }
 0x12039c82 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12039c88; continue;
 }
 0x12039c88 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x12039cd8; continue; }
  pc = 0x12039c90; continue;
 }
 0x12039c90 => {
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x12039cb4; continue; }
  pc = 0x12039c95; continue;
 }
 0x12039c95 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x12039cd8; continue; }
  pc = 0x12039cad; continue;
 }
 0x12039cad => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039cd8; continue;
 }
 0x12039cb4 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x12039cd8; continue; }
  pc = 0x12039cd2; continue;
 }
 0x12039cd2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039cd8; continue;
 }
 0x12039cd8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(cpu.ecx); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12039da6; continue; }
  pc = 0x12039cfc; continue;
 }
 0x12039cfc => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x12039d12; continue; }
  pc = 0x12039d0f; continue;
 }
 0x12039d0f => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x12039d12; continue;
 }
 0x12039d12 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x12039d94; continue; }
  pc = 0x12039d38; continue;
 }
 0x12039d38 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x13u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x12039d6b; continue; }
  pc = 0x12039d4a; continue;
 }
 0x12039d4a => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12039d5e; continue; }
  pc = 0x12039d50; continue;
 }
 0x12039d50 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039d5e; continue;
 }
 0x12039d5e => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x12039d90; continue;
 }
 0x12039d6b => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12039d81; continue; }
  pc = 0x12039d71; continue;
 }
 0x12039d71 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039d81; continue;
 }
 0x12039d81 => {
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  pc = 0x12039d90; continue;
 }
 0x12039d90 => {
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12039d94; continue;
 }
 0x12039d94 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x12039da9; continue;
 }
 0x12039da6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x12039da9; continue;
 }
 0x12039da9 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x12039eff; continue;
 }
 0x12039db8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12039f02; continue;
 }
 0x12039dbf => {
  if (cpu.sf == cpu.of) { pc = 0x12039eff; continue; }
  pc = 0x12039dc5; continue;
 }
 0x12039dc5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.esi); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x12039dea; continue; }
  pc = 0x12039de7; continue;
 }
 0x12039de7 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12039dea; continue;
 }
 0x12039dea => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x12039e79; continue; }
  pc = 0x12039df4; continue;
 }
 0x12039df4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x12039e03; continue; }
  pc = 0x12039e00; continue;
 }
 0x12039e00 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12039e03; continue;
 }
 0x12039e03 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x12039e52; continue; }
  pc = 0x12039e0b; continue;
 }
 0x12039e0b => {
  { cpu.sub32(cpu.esi, 0x20u32); }
  if !cpu.cf { pc = 0x12039e2e; continue; }
  pc = 0x12039e10; continue;
 }
 0x12039e10 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x12039e4f; continue; }
  pc = 0x12039e27; continue;
 }
 0x12039e27 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039e4f; continue;
 }
 0x12039e2e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x12039e4f; continue; }
  pc = 0x12039e49; continue;
 }
 0x12039e49 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039e4f; continue;
 }
 0x12039e4f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x12039e52; continue;
 }
 0x12039e52 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x12039e79; continue; }
  pc = 0x12039e76; continue;
 }
 0x12039e76 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x12039e79; continue;
 }
 0x12039e79 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x12039ef6; continue; }
  pc = 0x12039e9a; continue;
 }
 0x12039e9a => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x12039ecd; continue; }
  pc = 0x12039eac; continue;
 }
 0x12039eac => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12039ec0; continue; }
  pc = 0x12039eb2; continue;
 }
 0x12039eb2 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039ec0; continue;
 }
 0x12039ec0 => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x12039ef2; continue;
 }
 0x12039ecd => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x12039ee3; continue; }
  pc = 0x12039ed3; continue;
 }
 0x12039ed3 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12039ee3; continue;
 }
 0x12039ee3 => {
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  pc = 0x12039ef2; continue;
 }
 0x12039ef2 => {
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12039ef6; continue;
 }
 0x12039ef6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x12039eff; continue;
 }
 0x12039eff => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x12039f02; continue;
 }
 0x12039f02 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12039f07(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12039f07); }
 let mut pc: u32 = 0x12039f07;
 loop { match pc {
 0x12039f07 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x480u32; cpu.push(v); }
  cpu.push(0x12039f1a); f_12035606(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x12039f29; continue; }
  pc = 0x12039f21; continue;
 }
 0x12039f21 => {
  { let v = 0x1bu32; cpu.push(v); }
  cpu.push(0x12039f28); f_12035850(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x12039f29; continue;
 }
 0x12039f29 => {
  { let v: u32 = cpu.esi; cpu.w32(0x123509e0u32, v); }
  { let v: u32 = 0x20u32; cpu.w32(0x12350ae0u32, v); }
  { let v: u32 = 0x480u32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x12039f3f; continue;
 }
 0x12039f3f => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.cf { pc = 0x12039f61; continue; }
  pc = 0x12039f43; continue;
 }
 0x12039f43 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x123509e0u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  pc = 0x12039f3f; continue;
 }
 0x12039f61 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x120410a0u32); cpu.push(0x12039f6b); cpu.call(t);
  { cpu.sub16(cpu.r16(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x1203a047; continue; }
  pc = 0x12039f76; continue;
 }
 0x12039f76 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203a047; continue; }
  pc = 0x12039f81; continue;
 }
 0x12039f81 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x800u32; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x12039f97; continue; }
  pc = 0x12039f95; continue;
 }
 0x12039f95 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x12039f97; continue;
 }
 0x12039f97 => {
  { cpu.sub32(cpu.r32(0x12350ae0u32), cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x12039ff5; continue; }
  pc = 0x12039f9f; continue;
 }
 0x12039f9f => {
  { let v: u32 = 0x123509e4u32; cpu.esi = v; }
  pc = 0x12039fa4; continue;
 }
 0x12039fa4 => {
  { let v = 0x480u32; cpu.push(v); }
  cpu.push(0x12039fae); f_12035606(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x12039fef; continue; }
  pc = 0x12039fb3; continue;
 }
 0x12039fb3 => {
  { let v: u32 = cpu.r32(0x12350ae0u32).wrapping_add(0x20u32); cpu.w32(0x12350ae0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x480u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x12039fc2; continue;
 }
 0x12039fc2 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x12039fe2; continue; }
  pc = 0x12039fc6; continue;
 }
 0x12039fc6 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x480u32); cpu.ecx = v; }
  pc = 0x12039fc2; continue;
 }
 0x12039fe2 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x12350ae0u32), cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x12039fa4; continue; }
  pc = 0x12039fed; continue;
 }
 0x12039fed => {
  pc = 0x12039ff5; continue;
 }
 0x12039fef => {
  { let v: u32 = cpu.r32(0x12350ae0u32); cpu.edi = v; }
  pc = 0x12039ff5; continue;
 }
 0x12039ff5 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203a047; continue; }
  pc = 0x12039ffb; continue;
 }
 0x12039ffb => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x1203a03d; continue; }
  pc = 0x1203a005; continue;
 }
 0x1203a005 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1203a03d; continue; }
  pc = 0x1203a00b; continue;
 }
 0x1203a00b => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if !cpu.zf { pc = 0x1203a01a; continue; }
  pc = 0x1203a00f; continue;
 }
 0x1203a00f => {
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x1204109cu32); cpu.push(0x1203a016); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203a03d; continue; }
  pc = 0x1203a01a; continue;
 }
 0x1203a01a => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x123509e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203a03d; continue;
 }
 0x1203a03d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x12039ffb; continue; }
  pc = 0x1203a047; continue;
 }
 0x1203a047 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1203a049; continue;
 }
 0x1203a049 => {
  { let v: u32 = cpu.r32(0x123509e0u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0xffffffffu32); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if !cpu.zf { pc = 0x1203a0a8; continue; }
  pc = 0x1203a05b; continue;
 }
 0x1203a05b => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u8 = 0x81u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1203a068; continue; }
  pc = 0x1203a063; continue;
 }
 0x1203a063 => {
  { let v = 0xfffffff6u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203a072; continue;
 }
 0x1203a068 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffff5u32); cpu.eax = v; }
  pc = 0x1203a072; continue;
 }
 0x1203a072 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x12041098u32); cpu.push(0x1203a079); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1203a097; continue; }
  pc = 0x1203a080; continue;
 }
 0x1203a080 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x1204109cu32); cpu.push(0x1203a087); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203a097; continue; }
  pc = 0x1203a08b; continue;
 }
 0x1203a08b => {
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1203a09d; continue; }
  pc = 0x1203a097; continue;
 }
 0x1203a097 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x40u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203a0ac; continue;
 }
 0x1203a09d => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x1203a0ac; continue; }
  pc = 0x1203a0a2; continue;
 }
 0x1203a0a2 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x8u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203a0ac; continue;
 }
 0x1203a0a8 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x80u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1203a0ac; continue;
 }
 0x1203a0ac => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203a049; continue; }
  pc = 0x1203a0b2; continue;
 }
 0x1203a0b2 => {
  { let v = cpu.r32(0x12350ae0u32); cpu.push(v); }
  let t = cpu.r32(0x12041094u32); cpu.push(0x1203a0be); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a0c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a0c3); }
 let mut pc: u32 = 0x1203a0c3;
 loop { match pc {
 0x1203a0c3 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x123509e0u32; cpu.esi = v; }
  pc = 0x1203a0cb; continue;
 }
 0x1203a0cb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203a108; continue; }
  pc = 0x1203a0d1; continue;
 }
 0x1203a0d1 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.cf { pc = 0x1203a0fd; continue; }
  pc = 0x1203a0dc; continue;
 }
 0x1203a0dc => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.ebx = v; }
  pc = 0x1203a0df; continue;
 }
 0x1203a0df => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x1203a0ec; continue; }
  pc = 0x1203a0e5; continue;
 }
 0x1203a0e5 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1204105cu32); cpu.push(0x1203a0ec); cpu.call(t);
  pc = 0x1203a0ec; continue;
 }
 0x1203a0ec => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x24u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x1203a0df; continue; }
  pc = 0x1203a0fd; continue;
 }
 0x1203a0fd => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1203a104); f_12035692(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203a108; continue;
 }
 0x1203a108 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x12350ae0u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203a0cb; continue; }
  pc = 0x1203a113; continue;
 }
 0x1203a113 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a117(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a117); }
 let mut pc: u32 = 0x1203a117;
 loop { match pc {
 0x1203a117 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x12351b28u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1203a129; continue; }
  pc = 0x1203a124; continue;
 }
 0x1203a124 => {
  cpu.push(0x1203a129); f_1203e03b(cpu);
  pc = 0x1203a129; continue;
 }
 0x1203a129 => {
  { let v: u32 = cpu.r32(0x1219e704u32); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1203a131; continue;
 }
 0x1203a131 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1203a149; continue; }
  pc = 0x1203a137; continue;
 }
 0x1203a137 => {
  { cpu.sub8((cpu.eax as u8), 0x3du8); }
  if cpu.zf { pc = 0x1203a13c; continue; }
  pc = 0x1203a13b; continue;
 }
 0x1203a13b => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1203a13c; continue;
 }
 0x1203a13c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203a142); f_12037f10(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  pc = 0x1203a131; continue;
 }
 0x1203a149 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203a156); f_12035606(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x1219e734u32, v); }
  if !cpu.zf { pc = 0x1203a16b; continue; }
  pc = 0x1203a163; continue;
 }
 0x1203a163 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1203a16a); f_12035850(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203a16b; continue;
 }
 0x1203a16b => {
  { let v: u32 = cpu.r32(0x1219e704u32); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1203a1ae; continue; }
  pc = 0x1203a175; continue;
 }
 0x1203a175 => {
  { let v = cpu.ebp; cpu.push(v); }
  pc = 0x1203a176; continue;
 }
 0x1203a176 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203a17c); f_12037f10(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x3du8); }
  if cpu.zf { pc = 0x1203a1a7; continue; }
  pc = 0x1203a185; continue;
 }
 0x1203a185 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1203a18b); f_12035606(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1203a19a; continue; }
  pc = 0x1203a192; continue;
 }
 0x1203a192 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1203a199); f_12035850(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203a19a; continue;
 }
 0x1203a19a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1203a1a2); f_1203adc0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203a1a7; continue;
 }
 0x1203a1a7 => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1203a176; continue; }
  pc = 0x1203a1ad; continue;
 }
 0x1203a1ad => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x1203a1ae; continue;
 }
 0x1203a1ae => {
  { let v = cpu.r32(0x1219e704u32); cpu.push(v); }
  cpu.push(0x1203a1b9); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1219e704u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x12351b24u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a1d0); }
 let mut pc: u32 = 0x1203a1d0;
 loop { match pc {
 0x1203a1d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x12351b28u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1203a1e7; continue; }
  pc = 0x1203a1e2; continue;
 }
 0x1203a1e2 => {
  cpu.push(0x1203a1e7); f_1203e03b(cpu);
  pc = 0x1203a1e7; continue;
 }
 0x1203a1e7 => {
  { let v: u32 = 0x1219e800u32; cpu.esi = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x120410a4u32); cpu.push(0x1203a1f9); cpu.call(t);
  { let v: u32 = cpu.r32(0x12351b34u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1219e744u32, v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1203a20c; continue; }
  pc = 0x1203a20a; continue;
 }
 0x1203a20a => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1203a20c; continue;
 }
 0x1203a20c => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203a21c); f_1203a269(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203a22b); f_12035606(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x1203a23c; continue; }
  pc = 0x1203a234; continue;
 }
 0x1203a234 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x1203a23b); f_12035850(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203a23c; continue;
 }
 0x1203a23c => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203a252); f_1203a269(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1219e72cu32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1219e728u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a269(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a269); }
 let mut pc: u32 = 0x1203a269;
 loop { match pc {
 0x1203a269 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1203a293; continue; }
  pc = 0x1203a28b; continue;
 }
 0x1203a28b => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203a293; continue;
 }
 0x1203a293 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x1203a2dc; continue; }
  pc = 0x1203a298; continue;
 }
 0x1203a298 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.edx as u8), 0x22u8); }
  if cpu.zf { pc = 0x1203a2ca; continue; }
  pc = 0x1203a2a1; continue;
 }
 0x1203a2a1 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203a2ca; continue; }
  pc = 0x1203a2a5; continue;
 }
 0x1203a2a5 => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x123508c1u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x1203a2bd; continue; }
  pc = 0x1203a2b1; continue;
 }
 0x1203a2b1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203a2bd; continue; }
  pc = 0x1203a2b7; continue;
 }
 0x1203a2b7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1203a2bd; continue;
 }
 0x1203a2bd => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203a298; continue; }
  pc = 0x1203a2c3; continue;
 }
 0x1203a2c3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1203a298; continue;
 }
 0x1203a2ca => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203a2d4; continue; }
  pc = 0x1203a2d0; continue;
 }
 0x1203a2d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1203a2d4; continue;
 }
 0x1203a2d4 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x1203a31f; continue; }
  pc = 0x1203a2d9; continue;
 }
 0x1203a2d9 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1203a31f; continue;
 }
 0x1203a2dc => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203a2e7; continue; }
  pc = 0x1203a2e2; continue;
 }
 0x1203a2e2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1203a2e7; continue;
 }
 0x1203a2e7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x123508c1u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x1203a302; continue; }
  pc = 0x1203a2f6; continue;
 }
 0x1203a2f6 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203a301; continue; }
  pc = 0x1203a2fc; continue;
 }
 0x1203a2fc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1203a301; continue;
 }
 0x1203a301 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1203a302; continue;
 }
 0x1203a302 => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1203a310; continue; }
  pc = 0x1203a307; continue;
 }
 0x1203a307 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203a314; continue; }
  pc = 0x1203a30b; continue;
 }
 0x1203a30b => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x1203a2dc; continue; }
  pc = 0x1203a310; continue;
 }
 0x1203a310 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x1203a317; continue; }
  pc = 0x1203a314; continue;
 }
 0x1203a314 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x1203a31f; continue;
 }
 0x1203a317 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203a31f; continue; }
  pc = 0x1203a31b; continue;
 }
 0x1203a31b => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.esi), v); }
  pc = 0x1203a31f; continue;
 }
 0x1203a31f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203a323; continue;
 }
 0x1203a323 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1203a40c; continue; }
  pc = 0x1203a32c; continue;
 }
 0x1203a32c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1203a338; continue; }
  pc = 0x1203a333; continue;
 }
 0x1203a333 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x1203a33b; continue; }
  pc = 0x1203a338; continue;
 }
 0x1203a338 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1203a32c; continue;
 }
 0x1203a33b => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1203a40c; continue; }
  pc = 0x1203a344; continue;
 }
 0x1203a344 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1203a350; continue; }
  pc = 0x1203a348; continue;
 }
 0x1203a348 => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203a350; continue;
 }
 0x1203a350 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1203a355; continue;
 }
 0x1203a355 => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1203a35e; continue;
 }
 0x1203a35e => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5cu8); }
  if !cpu.zf { pc = 0x1203a367; continue; }
  pc = 0x1203a363; continue;
 }
 0x1203a363 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1203a35e; continue;
 }
 0x1203a367 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x1203a398; continue; }
  pc = 0x1203a36c; continue;
 }
 0x1203a36c => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1203a396; continue; }
  pc = 0x1203a371; continue;
 }
 0x1203a371 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1203a385; continue; }
  pc = 0x1203a378; continue;
 }
 0x1203a378 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x22u8); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if !cpu.zf { pc = 0x1203a385; continue; }
  pc = 0x1203a381; continue;
 }
 0x1203a381 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1203a388; continue;
 }
 0x1203a385 => {
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203a388; continue;
 }
 0x1203a388 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edx); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203a396; continue;
 }
 0x1203a396 => {
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  pc = 0x1203a398; continue;
 }
 0x1203a398 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1203a3ad; continue; }
  pc = 0x1203a39f; continue;
 }
 0x1203a39f => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1203a3a0; continue;
 }
 0x1203a3a0 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203a3a8; continue; }
  pc = 0x1203a3a4; continue;
 }
 0x1203a3a4 => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1203a3a8; continue;
 }
 0x1203a3a8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1203a3a0; continue; }
  pc = 0x1203a3ad; continue;
 }
 0x1203a3ad => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203a3fd; continue; }
  pc = 0x1203a3b3; continue;
 }
 0x1203a3b3 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1203a3c3; continue; }
  pc = 0x1203a3b9; continue;
 }
 0x1203a3b9 => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1203a3fd; continue; }
  pc = 0x1203a3be; continue;
 }
 0x1203a3be => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if cpu.zf { pc = 0x1203a3fd; continue; }
  pc = 0x1203a3c3; continue;
 }
 0x1203a3c3 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1203a3f7; continue; }
  pc = 0x1203a3c9; continue;
 }
 0x1203a3c9 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203a3e6; continue; }
  pc = 0x1203a3cd; continue;
 }
 0x1203a3cd => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x123508c1u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x1203a3df; continue; }
  pc = 0x1203a3d9; continue;
 }
 0x1203a3d9 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203a3df; continue;
 }
 0x1203a3df => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1203a3f5; continue;
 }
 0x1203a3e6 => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x123508c1u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x1203a3f5; continue; }
  pc = 0x1203a3f2; continue;
 }
 0x1203a3f2 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203a3f5; continue;
 }
 0x1203a3f5 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203a3f7; continue;
 }
 0x1203a3f7 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1203a355; continue;
 }
 0x1203a3fd => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1203a405; continue; }
  pc = 0x1203a401; continue;
 }
 0x1203a401 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1203a405; continue;
 }
 0x1203a405 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203a323; continue;
 }
 0x1203a40c => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1203a413; continue; }
  pc = 0x1203a410; continue;
 }
 0x1203a410 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1203a413; continue;
 }
 0x1203a413 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a41d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a41d); }
 let mut pc: u32 = 0x1203a41d;
 loop { match pc {
 0x1203a41d => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1219e904u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x120410b4u32); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1203a46b; continue; }
  pc = 0x1203a438; continue;
 }
 0x1203a438 => {
  let t = cpu.ebp; cpu.push(0x1203a43a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1203a44c; continue; }
  pc = 0x1203a440; continue;
 }
 0x1203a440 => {
  { let v: u32 = 0x1u32; cpu.w32(0x1219e904u32, v); }
  pc = 0x1203a474; continue;
 }
 0x1203a44c => {
  let t = cpu.r32(0x120410b0u32); cpu.push(0x1203a452); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1203a546; continue; }
  pc = 0x1203a45c; continue;
 }
 0x1203a45c => {
  { let v: u32 = 0x2u32; cpu.w32(0x1219e904u32, v); }
  pc = 0x1203a4fa; continue;
 }
 0x1203a46b => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1203a4f5; continue; }
  pc = 0x1203a474; continue;
 }
 0x1203a474 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x1203a484; continue; }
  pc = 0x1203a478; continue;
 }
 0x1203a478 => {
  let t = cpu.ebp; cpu.push(0x1203a47a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1203a546; continue; }
  pc = 0x1203a484; continue;
 }
 0x1203a484 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u16)); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if cpu.zf { pc = 0x1203a499; continue; }
  pc = 0x1203a48b; continue;
 }
 0x1203a48b => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x1203a48b; continue; }
  pc = 0x1203a492; continue;
 }
 0x1203a492 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x1203a48b; continue; }
  pc = 0x1203a499; continue;
 }
 0x1203a499 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x12041070u32); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  let t = cpu.edi; cpu.push(0x1203a4b2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x1203a4ea; continue; }
  pc = 0x1203a4b8; continue;
 }
 0x1203a4b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1203a4be); f_12035606(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1203a4ea; continue; }
  pc = 0x1203a4c7; continue;
 }
 0x1203a4c7 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1203a4d4); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203a4e6; continue; }
  pc = 0x1203a4d8; continue;
 }
 0x1203a4d8 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1203a4e1); f_12035692(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1203a4e6; continue;
 }
 0x1203a4e6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1203a4ea; continue;
 }
 0x1203a4ea => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x120410acu32); cpu.push(0x1203a4f1); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1203a548; continue;
 }
 0x1203a4f5 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1203a546; continue; }
  pc = 0x1203a4fa; continue;
 }
 0x1203a4fa => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if !cpu.zf { pc = 0x1203a50a; continue; }
  pc = 0x1203a4fe; continue;
 }
 0x1203a4fe => {
  let t = cpu.r32(0x120410b0u32); cpu.push(0x1203a504); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1203a546; continue; }
  pc = 0x1203a50a; continue;
 }
 0x1203a50a => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if cpu.zf { pc = 0x1203a51a; continue; }
  pc = 0x1203a510; continue;
 }
 0x1203a510 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1203a510; continue; }
  pc = 0x1203a515; continue;
 }
 0x1203a515 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1203a510; continue; }
  pc = 0x1203a51a; continue;
 }
 0x1203a51a => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1203a525); f_12035606(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x1203a530; continue; }
  pc = 0x1203a52c; continue;
 }
 0x1203a52c => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x1203a53b; continue;
 }
 0x1203a530 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203a538); f_1203b350(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1203a53b; continue;
 }
 0x1203a53b => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x120410a8u32); cpu.push(0x1203a542); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1203a548; continue;
 }
 0x1203a546 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1203a548; continue;
 }
 0x1203a548 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a54f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a54f); }
 let mut pc: u32 = 0x1203a54f;
 loop { match pc {
 0x1203a54f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a555(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a555); }
 let mut pc: u32 = 0x1203a555;
 loop { match pc {
 0x1203a555 => {
  { let v: u32 = cpu.r32(0x1219e70cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1203a56c; continue; }
  pc = 0x1203a55f; continue;
 }
 0x1203a55f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203a58d; continue; }
  pc = 0x1203a563; continue;
 }
 0x1203a563 => {
  { cpu.sub32(cpu.r32(0x1219e710u32), 0x1u32); }
  if !cpu.zf { pc = 0x1203a58d; continue; }
  pc = 0x1203a56c; continue;
 }
 0x1203a56c => {
  { let v = 0xfcu32; cpu.push(v); }
  cpu.push(0x1203a576); f_1203a58e(cpu);
  { let v: u32 = cpu.r32(0x1219e908u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203a582; continue; }
  pc = 0x1203a580; continue;
 }
 0x1203a580 => {
  let t = cpu.eax; cpu.push(0x1203a582); cpu.call(t);
  pc = 0x1203a582; continue;
 }
 0x1203a582 => {
  { let v = 0xffu32; cpu.push(v); }
  cpu.push(0x1203a58c); f_1203a58e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203a58d; continue;
 }
 0x1203a58d => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a58e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a58e); }
 let mut pc: u32 = 0x1203a58e;
 loop { match pc {
 0x1203a58e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1a4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x1204b420u32; cpu.eax = v; }
  pc = 0x1203a5a1; continue;
 }
 0x1203a5a1 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1203a5b0; continue; }
  pc = 0x1203a5a5; continue;
 }
 0x1203a5a5 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x1204b4b0u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203a5a1; continue; }
  pc = 0x1203a5b0; continue;
 }
 0x1203a5b0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x1204b420u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1203a6de; continue; }
  pc = 0x1203a5c2; continue;
 }
 0x1203a5c2 => {
  { let v: u32 = cpu.r32(0x1219e70cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1203a6b8; continue; }
  pc = 0x1203a5d0; continue;
 }
 0x1203a5d0 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203a5e1; continue; }
  pc = 0x1203a5d4; continue;
 }
 0x1203a5d4 => {
  { cpu.sub32(cpu.r32(0x1219e710u32), 0x1u32); }
  if cpu.zf { pc = 0x1203a6b8; continue; }
  pc = 0x1203a5e1; continue;
 }
 0x1203a5e1 => {
  { cpu.sub32(cpu.edx, 0xfcu32); }
  if cpu.zf { pc = 0x1203a6de; continue; }
  pc = 0x1203a5ed; continue;
 }
 0x1203a5ed => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x120410a4u32); cpu.push(0x1203a601); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1203a618; continue; }
  pc = 0x1203a605; continue;
 }
 0x1203a605 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x12041978u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203a616); f_1203adc0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203a618; continue;
 }
 0x1203a618 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  cpu.push(0x1203a62b); f_12037f10(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x3cu32); }
  if (cpu.cf || cpu.zf) { pc = 0x1203a65b; continue; }
  pc = 0x1203a632; continue;
 }
 0x1203a632 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203a63e); f_12037f10(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x3bu32); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x12041974u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203a658); f_12034930(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1203a65b; continue;
 }
 0x1203a65b => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x12041958u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203a66c); f_1203adc0(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203a679); f_1203add0(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x12041954u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203a68a); f_1203add0(cpu);
  { let v = cpu.r32(0x1204b424u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203a69c); f_1203add0(cpu);
  { let v = 0x12010u32; cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1204192cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203a6b2); f_1203e057(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1203a6de; continue;
 }
 0x1203a6b8 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x1204b424u32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1203a6cb); f_12037f10(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  let t = cpu.r32(0x12041098u32); cpu.push(0x1203a6d7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x120410b8u32); cpu.push(0x1203a6de); cpu.call(t);
  pc = 0x1203a6de; continue;
 }
 0x1203a6de => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a6e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a6e1); }
 let mut pc: u32 = 0x1203a6e1;
 loop { match pc {
 0x1203a6e1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203a6f2); f_1203a72c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi & cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.esi, cpu.eax); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203a709); f_1203a7be(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.fpu_control = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a716(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a716); }
 let mut pc: u32 = 0x1203a716;
 loop { match pc {
 0x1203a716 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xfff7ffffu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1203a729); f_1203a6e1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a72c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a72c); }
 let mut pc: u32 = 0x1203a72c;
 loop { match pc {
 0x1203a72c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x1203a73d; continue; }
  pc = 0x1203a73a; continue;
 }
 0x1203a73a => {
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203a73d; continue;
 }
 0x1203a73d => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1203a744; continue; }
  pc = 0x1203a742; continue;
 }
 0x1203a742 => {
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203a744; continue;
 }
 0x1203a744 => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1203a74b; continue; }
  pc = 0x1203a749; continue;
 }
 0x1203a749 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203a74b; continue;
 }
 0x1203a74b => {
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x1203a752; continue; }
  pc = 0x1203a750; continue;
 }
 0x1203a750 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203a752; continue;
 }
 0x1203a752 => {
  { cpu.and8((cpu.ebx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1203a759; continue; }
  pc = 0x1203a757; continue;
 }
 0x1203a757 => {
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203a759; continue;
 }
 0x1203a759 => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1203a763; continue; }
  pc = 0x1203a75e; continue;
 }
 0x1203a75e => {
  { let v: u32 = cpu.eax | 0x80000u32; cpu.eax = v; }
  pc = 0x1203a763; continue;
 }
 0x1203a763 => {
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0xc00u32; cpu.esi = v; }
  { let v: u32 = 0x300u32; cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = 0x200u32; cpu.ebp = v; }
  if cpu.zf { pc = 0x1203a79b; continue; }
  pc = 0x1203a77c; continue;
 }
 0x1203a77c => {
  { cpu.sub32(cpu.edx, 0x400u32); }
  if cpu.zf { pc = 0x1203a798; continue; }
  pc = 0x1203a784; continue;
 }
 0x1203a784 => {
  { cpu.sub32(cpu.edx, 0x800u32); }
  if cpu.zf { pc = 0x1203a794; continue; }
  pc = 0x1203a78c; continue;
 }
 0x1203a78c => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.zf { pc = 0x1203a79b; continue; }
  pc = 0x1203a790; continue;
 }
 0x1203a790 => {
  { let v: u32 = cpu.eax | cpu.edi; cpu.eax = v; }
  pc = 0x1203a79b; continue;
 }
 0x1203a794 => {
  { let v: u32 = cpu.eax | cpu.ebp; cpu.eax = v; }
  pc = 0x1203a79b; continue;
 }
 0x1203a798 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1203a79b; continue;
 }
 0x1203a79b => {
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x1203a7ab; continue; }
  pc = 0x1203a7a0; continue;
 }
 0x1203a7a0 => {
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if !cpu.zf { pc = 0x1203a7b0; continue; }
  pc = 0x1203a7a4; continue;
 }
 0x1203a7a4 => {
  { let v: u32 = cpu.eax | 0x10000u32; cpu.eax = v; }
  pc = 0x1203a7b0; continue;
 }
 0x1203a7ab => {
  { let v: u32 = cpu.eax | 0x20000u32; cpu.eax = v; }
  pc = 0x1203a7b0; continue;
 }
 0x1203a7b0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x10u8); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x1203a7bd; continue; }
  pc = 0x1203a7b8; continue;
 }
 0x1203a7b8 => {
  { let v: u32 = cpu.or32(cpu.eax, 0x40000u32); cpu.eax = v; }
  pc = 0x1203a7bd; continue;
 }
 0x1203a7bd => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a7be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a7be); }
 let mut pc: u32 = 0x1203a7be;
 loop { match pc {
 0x1203a7be => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x1203a7ce; continue; }
  pc = 0x1203a7cb; continue;
 }
 0x1203a7cb => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203a7ce; continue;
 }
 0x1203a7ce => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1203a7d5; continue; }
  pc = 0x1203a7d3; continue;
 }
 0x1203a7d3 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203a7d5; continue;
 }
 0x1203a7d5 => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1203a7dc; continue; }
  pc = 0x1203a7da; continue;
 }
 0x1203a7da => {
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203a7dc; continue;
 }
 0x1203a7dc => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1203a7e3; continue; }
  pc = 0x1203a7e1; continue;
 }
 0x1203a7e1 => {
  { let v: u8 = (cpu.eax as u8) | 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203a7e3; continue;
 }
 0x1203a7e3 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1203a7ea; continue; }
  pc = 0x1203a7e8; continue;
 }
 0x1203a7e8 => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203a7ea; continue;
 }
 0x1203a7ea => {
  { cpu.and32(cpu.ebx, 0x80000u32); }
  if cpu.zf { pc = 0x1203a7f4; continue; }
  pc = 0x1203a7f2; continue;
 }
 0x1203a7f2 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1203a7f4; continue;
 }
 0x1203a7f4 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x300u32; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0x200u32; cpu.esi = v; }
  if cpu.zf { pc = 0x1203a821; continue; }
  pc = 0x1203a804; continue;
 }
 0x1203a804 => {
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if cpu.zf { pc = 0x1203a81e; continue; }
  pc = 0x1203a80c; continue;
 }
 0x1203a80c => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x1203a819; continue; }
  pc = 0x1203a810; continue;
 }
 0x1203a810 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x1203a821; continue; }
  pc = 0x1203a814; continue;
 }
 0x1203a814 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0xcu8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1203a821; continue;
 }
 0x1203a819 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1203a821; continue;
 }
 0x1203a81e => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1203a821; continue;
 }
 0x1203a821 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x30000u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1203a837; continue; }
  pc = 0x1203a82b; continue;
 }
 0x1203a82b => {
  { cpu.sub32(cpu.ecx, 0x10000u32); }
  if !cpu.zf { pc = 0x1203a839; continue; }
  pc = 0x1203a833; continue;
 }
 0x1203a833 => {
  { let v: u32 = cpu.eax | cpu.esi; cpu.eax = v; }
  pc = 0x1203a839; continue;
 }
 0x1203a837 => {
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  pc = 0x1203a839; continue;
 }
 0x1203a839 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.and32(cpu.ebx, 0x40000u32); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x1203a846; continue; }
  pc = 0x1203a843; continue;
 }
 0x1203a843 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), 0x10u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1203a846; continue;
 }
 0x1203a846 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a847(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a847); }
 let mut pc: u32 = 0x1203a847;
 loop { match pc {
 0x1203a847 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.edx | 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))), cpu.edx); }
  if !cpu.zf { pc = 0x1203a88c; continue; }
  pc = 0x1203a870; continue;
 }
 0x1203a870 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x1203a887; continue; }
  pc = 0x1203a876; continue;
 }
 0x1203a876 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  pc = 0x1203a879; continue;
 }
 0x1203a879 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x1203a88c; continue; }
  pc = 0x1203a87e; continue;
 }
 0x1203a87e => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203a879; continue; }
  pc = 0x1203a887; continue;
 }
 0x1203a887 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203a88c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a890); }
 let mut pc: u32 = 0x1203a890;
 loop { match pc {
 0x1203a890 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  cpu.push(0x1203a8c0); f_1203e29f(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if cpu.sf { pc = 0x1203a8e2; continue; }
  pc = 0x1203a8c6; continue;
 }
 0x1203a8c6 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x1203a8c9; continue;
 }
 0x1203a8c9 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203a8e2; continue; }
  pc = 0x1203a8cd; continue;
 }
 0x1203a8cd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  cpu.push(0x1203a8d7); f_1203e29f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x4u32); cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1203a8c9; continue; }
  pc = 0x1203a8e2; continue;
 }
 0x1203a8e2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a8e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a8e6); }
 let mut pc: u32 = 0x1203a8e6;
 loop { match pc {
 0x1203a8e6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); }
  if cpu.zf { pc = 0x1203a94a; continue; }
  pc = 0x1203a929; continue;
 }
 0x1203a929 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203a933); f_1203a847(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203a947; continue; }
  pc = 0x1203a939; continue;
 }
 0x1203a939 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1203a942); f_1203a890(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203a947; continue;
 }
 0x1203a947 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1203a94a; continue;
 }
 0x1203a94a => {
  { let v: u32 = cpu.edx | 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x1203a96a; continue; }
  pc = 0x1203a95e; continue;
 }
 0x1203a95e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.stos(4, true); }
  pc = 0x1203a96a; continue;
 }
 0x1203a96a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a972(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a972); }
 let mut pc: u32 = 0x1203a972;
 loop { match pc {
 0x1203a972 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1203a980; continue;
 }
 0x1203a980 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.add32(cpu.eax, 0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x1203a980; continue; }
  pc = 0x1203a98b; continue;
 }
 0x1203a98b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a98d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a98d); }
 let mut pc: u32 = 0x1203a98d;
 loop { match pc {
 0x1203a98d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a999(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a999); }
 let mut pc: u32 = 0x1203a999;
 loop { match pc {
 0x1203a999 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x1203a99f; continue;
 }
 0x1203a99f => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x1203a9b1; continue; }
  pc = 0x1203a9a4; continue;
 }
 0x1203a9a4 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1203a99f; continue; }
  pc = 0x1203a9ad; continue;
 }
 0x1203a9ad => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203a9b1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203a9b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203a9b4); }
 let mut pc: u32 = 0x1203a9b4;
 loop { match pc {
 0x1203a9b4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = !cpu.esi; cpu.esi = v; }
  pc = 0x1203a9ea; continue;
 }
 0x1203a9ea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.eax | cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1203a9ea; continue; }
  pc = 0x1203aa0e; continue;
 }
 0x1203aa0e => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  pc = 0x1203aa1c; continue;
 }
 0x1203aa1c => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1203aa2f; continue; }
  pc = 0x1203aa20; continue;
 }
 0x1203aa20 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x1203aa36; continue;
 }
 0x1203aa2f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x1203aa36; continue;
 }
 0x1203aa36 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if !cpu.sf { pc = 0x1203aa1c; continue; }
  pc = 0x1203aa3c; continue;
 }
 0x1203aa3c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203aa41(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203aa41); }
 let mut pc: u32 = 0x1203aa41;
 loop { match pc {
 0x1203aa41 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.eax)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx & 0x8000u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx & 0x7fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x3fffu32); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, 0xffffc001u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1203aaae; continue; }
  pc = 0x1203aa88; continue;
 }
 0x1203aa88 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203aa93); f_1203a999(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1203ab6d; continue; }
  pc = 0x1203aa9c; continue;
 }
 0x1203aa9c => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203aaa5); f_1203a98d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203aaa6; continue;
 }
 0x1203aaa6 => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x1203aaa8; continue;
 }
 0x1203aaa8 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1203ab6f; continue;
 }
 0x1203aaae => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203aabb); f_1203a972(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203aac7); f_1203a8e6(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1203aacf; continue; }
  pc = 0x1203aace; continue;
 }
 0x1203aace => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1203aacf; continue;
 }
 0x1203aacf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.edi))); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x1203aae7; continue; }
  pc = 0x1203aadb; continue;
 }
 0x1203aadb => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203aae4); f_1203a98d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203ab23; continue;
 }
 0x1203aae7 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1203ab2a; continue; }
  pc = 0x1203aaeb; continue;
 }
 0x1203aaeb => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203aafc); f_1203a972(cpu);
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ab06); f_1203a9b4(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ab12); f_1203a8e6(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ab20); f_1203a9b4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  pc = 0x1203ab23; continue;
 }
 0x1203ab23 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1203aaa6; continue;
 }
 0x1203ab2a => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x1203ab56; continue; }
  pc = 0x1203ab2e; continue;
 }
 0x1203ab2e => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ab37); f_1203a98d(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ab47); f_1203a9b4(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x1203aaa8; continue;
 }
 0x1203ab56 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) & 0x7fu8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  cpu.push(0x1203ab6b); f_1203a9b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1203ab6d; continue;
 }
 0x1203ab6d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1203ab6f; continue;
 }
 0x1203ab6f => {
  { let v = 0x1fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.edi))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.sbb32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x80000000u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi | cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi | cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, 0x40u32); }
  if !cpu.zf { pc = 0x1203ab9e; continue; }
  pc = 0x1203ab91; continue;
 }
 0x1203ab91 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203aba8; continue;
 }
 0x1203ab9e => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if !cpu.zf { pc = 0x1203aba8; continue; }
  pc = 0x1203aba3; continue;
 }
 0x1203aba3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1203aba8; continue;
 }
 0x1203aba8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203abad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203abad); }
 let mut pc: u32 = 0x1203abad;
 loop { match pc {
 0x1203abad => {
  { let v = 0x1204b4b0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1203abbf); f_1203aa41(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203abc3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203abc3); }
 let mut pc: u32 = 0x1203abc3;
 loop { match pc {
 0x1203abc3 => {
  { let v = 0x1204b4c8u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1203abd5); f_1203aa41(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203abd9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203abd9); }
 let mut pc: u32 = 0x1203abd9;
 loop { match pc {
 0x1203abd9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203abf5); f_1203bdf9(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ac01); f_1203abad(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ac06(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ac06); }
 let mut pc: u32 = 0x1203ac06;
 loop { match pc {
 0x1203ac06 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ac22); f_1203bdf9(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203ac2e); f_1203abc3(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ac33(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ac33); }
 let mut pc: u32 = 0x1203ac33;
 loop { match pc {
 0x1203ac33 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1203ac70; continue; }
  pc = 0x1203ac51; continue;
 }
 0x1203ac51 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1203ac56; continue;
 }
 0x1203ac56 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203ac62; continue; }
  pc = 0x1203ac5c; continue;
 }
 0x1203ac5c => {
  { let v: u32 = (cpu.edx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x1203ac65; continue;
 }
 0x1203ac62 => {
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1203ac65; continue;
 }
 0x1203ac65 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1203ac56; continue; }
  pc = 0x1203ac6d; continue;
 }
 0x1203ac6d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1203ac70; continue;
 }
 0x1203ac70 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x1203ac89; continue; }
  pc = 0x1203ac77; continue;
 }
 0x1203ac77 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x35u8); }
  if (cpu.sf != cpu.of) { pc = 0x1203ac89; continue; }
  pc = 0x1203ac7c; continue;
 }
 0x1203ac7c => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x39u8); }
  if !cpu.zf { pc = 0x1203ac87; continue; }
  pc = 0x1203ac82; continue;
 }
 0x1203ac82 => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203ac7c; continue;
 }
 0x1203ac87 => {
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203ac89; continue;
 }
 0x1203ac89 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x31u8); }
  if !cpu.zf { pc = 0x1203ac93; continue; }
  pc = 0x1203ac8e; continue;
 }
 0x1203ac8e => {
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.edx))); cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x1203aca5; continue;
 }
 0x1203ac93 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203ac99); f_12037f10(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1203aca2); f_1203af10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x1203aca5; continue;
 }
 0x1203aca5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203acaa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203acaa); }
 let mut pc: u32 = 0x1203acaa;
 loop { match pc {
 0x1203acaa => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1203acbf); f_1203ad06(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11u32; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(2, false); }
  cpu.push(0x1203acda); f_1203e440(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r8(0xffffffdau32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r16(0xffffffd8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1203acfa); f_1203adc0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203ad06(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203ad06); }
 let mut pc: u32 = 0x1203ad06;
 loop { match pc {
 0x1203ad06 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u16 = cpu.r16(0x6u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = 0x7ffu32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = (cpu.ecx as u16) as u32; cpu.ebx = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.eax & 0xfffffu32; cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1203ad54; continue; }
  pc = 0x1203ad41; continue;
 }
 0x1203ad41 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x1203ad4d; continue; }
  pc = 0x1203ad45; continue;
 }
 0x1203ad45 => {
  { let v: u32 = 0x3c00u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x1203ad75; continue;
 }
 0x1203ad4d => {
  { let v: u32 = 0x7fffu32; cpu.edi = v; }
  pc = 0x1203ad75; continue;
 }
 0x1203ad54 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1203ad6c; continue; }
  pc = 0x1203ad5a; continue;
 }
 0x1203ad5a => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x1203ad6c; continue; }
  pc = 0x1203ad5e; continue;
 }
 0x1203ad5e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203adb7; continue;
 }
 0x1203ad6c => {
  { let v: u32 = 0x3c01u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1203ad75; continue;
 }
 0x1203ad75 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 21u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 11u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 11u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203ad8d; continue;
 }
 0x1203ad8d => {
  { cpu.and32(cpu.esi, cpu.ecx); }
  if !cpu.zf { pc = 0x1203adae; continue; }
  pc = 0x1203ad91; continue;
 }
 0x1203ad91 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, 31u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx | cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi.wrapping_add(0xffffu32); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x1203ad8d; continue;
 }
 0x1203adae => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1203adb7; continue;
 }
 0x1203adb7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1203adc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1203adc0); }
 let mut pc: u32 = 0x1203adc0;
 loop { match pc {
 0x1203adc0 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x1203ae31; continue;
 }
 0x1203ae31 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x1203ae56; continue; }
  pc = 0x1203ae3d; continue;
 }
 0x1203ae3d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203aea8; continue; }
  pc = 0x1203ae44; continue;
 }
 0x1203ae44 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x1203ae3d; continue; }
  pc = 0x1203ae4f; continue;
 }
 0x1203ae4f => {
  pc = 0x1203ae56; continue;
 }
 0x1203ae51 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x1203ae56; continue;
 }
 0x1203ae56 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x1203ae51; continue; }
  pc = 0x1203ae70; continue;
 }
 0x1203ae70 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1203aea8; continue; }
  pc = 0x1203ae74; continue;
 }
 0x1203ae74 => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x1203ae9f; continue; }
  pc = 0x1203ae78; continue;
 }
 0x1203ae78 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x1203ae92; continue; }
  pc = 0x1203ae80; continue;
 }
 0x1203ae80 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if cpu.zf { pc = 0x1203ae8a; continue; }
  pc = 0x1203ae88; continue;
 }
 0x1203ae88 => {
  pc = 0x1203ae51; continue;
 }
 0x1203ae8a => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203ae92 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203ae9f => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1203aea8 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
