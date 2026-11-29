#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_11120370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120370); }
 let mut pc: u32 = 0x11120370;
 loop { match pc {
 0x11120370 => {
  { let v = 0x11187fd8u32; cpu.push(v); }
  { let v = 0x11187fccu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118801cu32; cpu.push(v); }
  { let v: u32 = 0x112c9f50u32; cpu.ecx = v; }
  cpu.push(0x11120390); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111203b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111203b0); }
 let mut pc: u32 = 0x111203b0;
 loop { match pc {
 0x111203b0 => {
  { let v: u32 = 0x112c9f50u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111203c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111203c0); }
 let mut pc: u32 = 0x111203c0;
 loop { match pc {
 0x111203c0 => {
  cpu.push(0x111203c5); f_111203d0(cpu);
  pc = 0x111203f0; continue;
 }
 0x111203f0 => {
  { let v = 0x11120400u32; cpu.push(v); }
  cpu.push(0x111203fa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111203d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111203d0); }
 let mut pc: u32 = 0x111203d0;
 loop { match pc {
 0x111203d0 => {
  { let v = 0x11187f30u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11187f28u32; cpu.push(v); }
  { let v: u32 = 0x112ca170u32; cpu.ecx = v; }
  cpu.push(0x111203ea); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120400); }
 let mut pc: u32 = 0x11120400;
 loop { match pc {
 0x11120400 => {
  { let v: u32 = 0x112ca170u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120410); }
 let mut pc: u32 = 0x11120410;
 loop { match pc {
 0x11120410 => {
  cpu.push(0x11120415); f_11120420(cpu);
  pc = 0x11120450; continue;
 }
 0x11120450 => {
  { let v = 0x11120460u32; cpu.push(v); }
  cpu.push(0x1112045a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120420); }
 let mut pc: u32 = 0x11120420;
 loop { match pc {
 0x11120420 => {
  { let v = 0x240u32; cpu.push(v); }
  { let v = 0x11120480u32; cpu.push(v); }
  { let v = 0x111870f8u32; cpu.push(v); }
  { let v = 0x11173e7cu32; cpu.push(v); }
  { let v = 0x11187f60u32; cpu.push(v); }
  { let v = 0x1118802cu32; cpu.push(v); }
  { let v: u32 = 0x112ca330u32; cpu.ecx = v; }
  cpu.push(0x11120448); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120460); }
 let mut pc: u32 = 0x11120460;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11120460 => {
  { let v: u8 = cpu.r8(0x112c9a98u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1112047e; continue; }
  pc = 0x1112046c; continue;
 }
 0x1112046c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112c9a98u32, v); }
  { let v: u32 = 0x112ca330u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x1112047e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120480); }
 let mut pc: u32 = 0x11120480;
 loop { match pc {
 0x11120480 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1115197bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x240u32; cpu.push(v); }
  cpu.push(0x111204a0); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111204c9; continue; }
  pc = 0x111204b3; continue;
 }
 0x111204b3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x111204ba); f_11120540(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111204c9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111204e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111204e0); }
 let mut pc: u32 = 0x111204e0;
 loop { match pc {
 0x111204e0 => {
  { let v: u32 = 0x112ca330u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111204f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111204f0); }
 let mut pc: u32 = 0x111204f0;
 loop { match pc {
 0x111204f0 => {
  pc = 0x11120500; continue;
 }
 0x11120500 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x1111fc10u32; cpu.w32(0x1118711cu32, v); }
  { let v: u32 = 0x112caab0u32; cpu.w32(0x11187120u32, v); }
  { let v: u32 = 0x11120a60u32; cpu.w32(0x11187124u32, v); }
  { let v: u32 = 0x112ca910u32; cpu.w32(0x11187128u32, v); }
  { let v: u32 = 0x11120b00u32; cpu.w32(0x1118712cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11187130u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11187134u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120540); }
 let mut pc: u32 = 0x11120540;
 loop { match pc {
 0x11120540 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151998u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11120565); f_11118260(cpu);
  { let v: u32 = 0x11157d94u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x11120721; continue; }
  pc = 0x1112057f; continue;
 }
 0x1112057f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1f0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x220u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1d8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x111205a5; continue; }
  pc = 0x1112059a; continue;
 }
 0x1112059a => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x111205a2); f_11006df0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x111205a5; continue;
 }
 0x111205a5 => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1d4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x224u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xa4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x111205c4); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x218u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx | cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1d0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x1ccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x154u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x158u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1d4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x11120608); f_11120ba0(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.ecx = v; }
  { let v: u32 = 0x1e0u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x11120631; continue; }
  pc = 0x11120617; continue;
 }
 0x11120617 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11120620); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x111206e3; continue;
 }
 0x11120631 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x11120697; continue; }
  pc = 0x11120637; continue;
 }
 0x11120637 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x111206e3; continue; }
  pc = 0x11120643; continue;
 }
 0x11120643 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1112064a); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11120697; continue; }
  pc = 0x11120655; continue;
 }
 0x11120655 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x11120697; continue; }
  pc = 0x11120662; continue;
 }
 0x11120662 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11120688; continue; }
  pc = 0x11120675; continue;
 }
 0x11120675 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11120675; continue; }
  pc = 0x11120688; continue;
 }
 0x11120688 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x111206e3; continue;
 }
 0x11120697 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x111206b4); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x111206e3; continue;
 }
 0x111206e3 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ 0x4u32; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x230u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x200u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x3f000000u32; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x234u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x238u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x23cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11120721 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120740); }
 let mut pc: u32 = 0x11120740;
 loop { match pc {
 0x11120740 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1112074f); f_11029b30(cpu);
  { let v: u32 = 0x1c0u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112075d); f_1102df40(cpu);
  { let v: u32 = 0x194u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1112076b); f_1102e300(cpu);
  { let v: u32 = 0x198u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120779); f_1102e300(cpu);
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120787); f_1102dec0(cpu);
  { let v: u32 = 0x1a0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120795); f_1102dec0(cpu);
  { let v: u32 = 0x1a4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111207a3); f_1102dec0(cpu);
  { let v: u32 = 0x1a8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111207b1); f_1102dec0(cpu);
  { let v: u32 = 0x1b4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x111207bf); f_1102dec0(cpu);
  { let v: u32 = 0x1b8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111207cd); f_1102dec0(cpu);
  { let v: u32 = 0x1acu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111207db); f_1102dec0(cpu);
  { let v: u32 = 0x1b0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x111207e9); f_1102dec0(cpu);
  { let v: u32 = 0x1bcu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111207f7); f_1102e450(cpu);
  { let v: u32 = 0x1ccu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120805); f_1102dec0(cpu);
  { let v: u32 = 0x1d0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120813); f_1102dec0(cpu);
  { let v: u32 = 0x1d4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120821); f_1102dec0(cpu);
  { let v: u32 = 0x1d8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112082f); f_1102dec0(cpu);
  { let v: u32 = 0x1dcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1112083d); f_1102dec0(cpu);
  { let v: u32 = 0x1e0u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1112084b); f_1102e450(cpu);
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.edi)), 0x1u32); }
  if !cpu.zf { pc = 0x1112085d; continue; }
  pc = 0x11120851; continue;
 }
 0x11120851 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112085d); f_11119f80(cpu);
  pc = 0x1112085d; continue;
 }
 0x1112085d => {
  { let v: u32 = 0x1e4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1112086b); f_1102e450(cpu);
  { let v: u32 = 0x1e8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120879); f_1102e450(cpu);
  { let v: u32 = 0x1ecu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120887); f_1102e450(cpu);
  { let v: u32 = 0x1f0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120895); f_1102e130(cpu);
  { let v: u32 = 0x200u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111208a3); f_1102dec0(cpu);
  { let v: u32 = 0x204u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111208b1); f_1102dec0(cpu);
  { let v: u32 = 0x208u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x111208bf); f_1102dec0(cpu);
  { let v: u32 = 0x20cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111208cd); f_1102df40(cpu);
  { let v: u32 = 0x218u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111208db); f_1102dec0(cpu);
  { let v: u32 = 0x21cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x111208e9); f_1102dec0(cpu);
  { let v: u32 = 0x220u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111208f7); f_1102dec0(cpu);
  { let v: u32 = 0x224u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120905); f_1102dec0(cpu);
  { let v: u32 = 0x228u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120913); f_1102dec0(cpu);
  { let v: u32 = 0x22cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120921); f_1102dec0(cpu);
  { let v: u32 = 0x230u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112092f); f_1102dec0(cpu);
  { let v: u32 = 0x234u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1112093d); f_1102dec0(cpu);
  { let v: u32 = 0x238u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1112094b); f_1102dec0(cpu);
  { let v: u32 = cpu.add32(cpu.esi, 0x23cu32); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11120959); f_1102dec0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120960); }
 let mut pc: u32 = 0x11120960;
 loop { match pc {
 0x11120960 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x230u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x238u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120980); }
 let mut pc: u32 = 0x11120980;
 loop { match pc {
 0x11120980 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x234u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x23cu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111209a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111209a0); }
 let mut pc: u32 = 0x111209a0;
 loop { match pc {
 0x111209a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x111209e3; continue; }
  pc = 0x111209b5; continue;
 }
 0x111209b5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x111209e3; continue; }
  pc = 0x111209bc; continue;
 }
 0x111209bc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x111209cf; continue; }
  pc = 0x111209c0; continue;
 }
 0x111209c0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x111209cc); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x111209cf; continue;
 }
 0x111209cf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111209d7); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x230u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x111209e3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111209ef); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x230u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120a00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120a00); }
 let mut pc: u32 = 0x11120a00;
 loop { match pc {
 0x11120a00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x11120a43; continue; }
  pc = 0x11120a15; continue;
 }
 0x11120a15 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11120a43; continue; }
  pc = 0x11120a1c; continue;
 }
 0x11120a1c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11120a2f; continue; }
  pc = 0x11120a20; continue;
 }
 0x11120a20 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11120a2c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11120a2f; continue;
 }
 0x11120a2f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11120a37); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x234u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11120a43 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11120a4f); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x234u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120a60); }
 let mut pc: u32 = 0x11120a60;
 loop { match pc {
 0x11120a60 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11120a99; continue; }
  pc = 0x11120a75; continue;
 }
 0x11120a75 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11120a99; continue; }
  pc = 0x11120a7c; continue;
 }
 0x11120a7c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11120a8f; continue; }
  pc = 0x11120a80; continue;
 }
 0x11120a80 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11120a8c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11120a8f; continue;
 }
 0x11120a8f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11120a97); f_1109df30(cpu);
  pc = 0x11120aaa; continue;
 }
 0x11120a99 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11120aa5); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11120aaa; continue;
 }
 0x11120aaa => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11120af0; continue; }
  pc = 0x11120ab1; continue;
 }
 0x11120ab1 => {
  { let v: u32 = cpu.r32(0x238u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x230u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11120ac6); f_110d16b0(cpu);
  { let v = cpu.rf32(0x238u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x230u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120ade); f_110de090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1118803cu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x11120aed); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x11120af0; continue;
 }
 0x11120af0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120b00); }
 let mut pc: u32 = 0x11120b00;
 loop { match pc {
 0x11120b00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11120b39; continue; }
  pc = 0x11120b15; continue;
 }
 0x11120b15 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11120b39; continue; }
  pc = 0x11120b1c; continue;
 }
 0x11120b1c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11120b2f; continue; }
  pc = 0x11120b20; continue;
 }
 0x11120b20 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11120b2c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11120b2f; continue;
 }
 0x11120b2f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11120b37); f_1109df30(cpu);
  pc = 0x11120b4a; continue;
 }
 0x11120b39 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11120b45); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11120b4a; continue;
 }
 0x11120b4a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11120b90; continue; }
  pc = 0x11120b51; continue;
 }
 0x11120b51 => {
  { let v: u32 = cpu.r32(0x23cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x234u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11120b66); f_110d16b0(cpu);
  { let v = cpu.rf32(0x23cu32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x234u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120b7e); f_110de090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1118803cu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x11120b8d); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x11120b90; continue;
 }
 0x11120b90 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120ba0); }
 let mut pc: u32 = 0x11120ba0;
 loop { match pc {
 0x11120ba0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1d4u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x22cu32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x11120bc5; continue; }
  pc = 0x11120bb8; continue;
 }
 0x11120bb8 => {
  { let v: u32 = 0x1u32; cpu.w32(0x1dcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11120bc5 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1dcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120be0); }
 let mut pc: u32 = 0x11120be0;
 loop { match pc {
 0x11120be0 => {
  cpu.push(0x11120be5); f_11120bf0(cpu);
  pc = 0x11120c20; continue;
 }
 0x11120c20 => {
  { let v = 0x11120c30u32; cpu.push(v); }
  cpu.push(0x11120c2a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120bf0); }
 let mut pc: u32 = 0x11120bf0;
 loop { match pc {
 0x11120bf0 => {
  { let v = 0x11188080u32; cpu.push(v); }
  { let v = 0x11188068u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118805cu32; cpu.push(v); }
  { let v: u32 = 0x112ca490u32; cpu.ecx = v; }
  cpu.push(0x11120c10); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120c30); }
 let mut pc: u32 = 0x11120c30;
 loop { match pc {
 0x11120c30 => {
  { let v: u32 = 0x112ca490u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120c40); }
 let mut pc: u32 = 0x11120c40;
 loop { match pc {
 0x11120c40 => {
  cpu.push(0x11120c45); f_11120c50(cpu);
  pc = 0x11120c80; continue;
 }
 0x11120c80 => {
  { let v = 0x11120c90u32; cpu.push(v); }
  cpu.push(0x11120c8a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120c50); }
 let mut pc: u32 = 0x11120c50;
 loop { match pc {
 0x11120c50 => {
  { let v = 0x230u32; cpu.push(v); }
  { let v = 0x11120cb0u32; cpu.push(v); }
  { let v = 0x11187138u32; cpu.push(v); }
  { let v = 0x111876e4u32; cpu.push(v); }
  { let v = 0x111880d8u32; cpu.push(v); }
  { let v = 0x111880c4u32; cpu.push(v); }
  { let v: u32 = 0x112c9fa0u32; cpu.ecx = v; }
  cpu.push(0x11120c78); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120c90); }
 let mut pc: u32 = 0x11120c90;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11120c90 => {
  { let v: u8 = cpu.r8(0x112c9a40u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11120cae; continue; }
  pc = 0x11120c9c; continue;
 }
 0x11120c9c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112c9a40u32, v); }
  { let v: u32 = 0x112c9fa0u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x11120cae => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120cb0); }
 let mut pc: u32 = 0x11120cb0;
 loop { match pc {
 0x11120cb0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111519c3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x230u32; cpu.push(v); }
  cpu.push(0x11120cd1); f_11065bd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11120d2a; continue; }
  pc = 0x11120ce6; continue;
 }
 0x11120ce6 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11120cee); f_1111a7a0(cpu);
  { let v: u32 = 0x22cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11120d0a); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x11157e14u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11120d2a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120d40); }
 let mut pc: u32 = 0x11120d40;
 loop { match pc {
 0x11120d40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11120d4f); f_11029b30(cpu);
  { let v: u32 = 0x1c0u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120d5d); f_1102df40(cpu);
  { let v: u32 = 0x194u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120d6b); f_1102e300(cpu);
  { let v: u32 = 0x198u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120d79); f_1102e300(cpu);
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120d87); f_1102dec0(cpu);
  { let v: u32 = 0x1a0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120d95); f_1102dec0(cpu);
  { let v: u32 = 0x1a4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120da3); f_1102dec0(cpu);
  { let v: u32 = 0x1a8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120db1); f_1102dec0(cpu);
  { let v: u32 = 0x1b4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120dbf); f_1102dec0(cpu);
  { let v: u32 = 0x1b8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120dcd); f_1102dec0(cpu);
  { let v: u32 = 0x1acu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120ddb); f_1102dec0(cpu);
  { let v: u32 = 0x1b0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120de9); f_1102dec0(cpu);
  { let v: u32 = 0x1bcu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120df7); f_1102e450(cpu);
  { let v: u32 = 0x1ccu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120e05); f_1102dec0(cpu);
  { let v: u32 = 0x1d0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120e13); f_1102dec0(cpu);
  { let v: u32 = 0x1d4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120e21); f_1102dec0(cpu);
  { let v: u32 = 0x1d8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120e2f); f_1102dec0(cpu);
  { let v: u32 = 0x1dcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120e3d); f_1102dec0(cpu);
  { let v: u32 = 0x1e0u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11120e4b); f_1102e450(cpu);
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.edi)), 0x1u32); }
  if !cpu.zf { pc = 0x11120e5d; continue; }
  pc = 0x11120e51; continue;
 }
 0x11120e51 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120e5d); f_11119f80(cpu);
  pc = 0x11120e5d; continue;
 }
 0x11120e5d => {
  { let v: u32 = 0x1e4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120e6b); f_1102e450(cpu);
  { let v: u32 = 0x1e8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120e79); f_1102e450(cpu);
  { let v: u32 = 0x1ecu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120e87); f_1102e450(cpu);
  { let v: u32 = 0x1f0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120e95); f_1102e130(cpu);
  { let v: u32 = 0x200u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120ea3); f_1102dec0(cpu);
  { let v: u32 = 0x204u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120eb1); f_1102dec0(cpu);
  { let v: u32 = 0x208u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120ebf); f_1102dec0(cpu);
  { let v: u32 = 0x20cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120ecd); f_1102df40(cpu);
  { let v: u32 = 0x218u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120edb); f_1102dec0(cpu);
  { let v: u32 = 0x21cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120ee9); f_1102dec0(cpu);
  { let v: u32 = 0x220u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11120ef7); f_1102dec0(cpu);
  { let v: u32 = 0x224u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120f05); f_1102dec0(cpu);
  { let v: u32 = 0x228u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11120f13); f_1102dec0(cpu);
  { let v: u32 = cpu.add32(cpu.esi, 0x22cu32); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11120f21); f_1102e450(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120f30); }
 let mut pc: u32 = 0x11120f30;
 loop { match pc {
 0x11120f30 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11120f38); f_11120f50(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x11120f48; continue; }
  pc = 0x11120f3f; continue;
 }
 0x11120f3f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11120f45); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x11120f48; continue;
 }
 0x11120f48 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120f50); }
 let mut pc: u32 = 0x11120f50;
 loop { match pc {
 0x11120f50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111519d8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x22cu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11120faf; continue; }
  pc = 0x11120f80; continue;
 }
 0x11120f80 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x11120fa5; continue; }
  pc = 0x11120f89; continue;
 }
 0x11120f89 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11120fa5; continue; }
  pc = 0x11120f8d; continue;
 }
 0x11120f8d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11120f9c; continue; }
  pc = 0x11120f93; continue;
 }
 0x11120f93 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11120f99); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11120f9c; continue;
 }
 0x11120f9c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11120fa2); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11120fa5; continue;
 }
 0x11120fa5 => {
  { let v: u32 = 0x0u32; cpu.w32(0x22cu32.wrapping_add(cpu.edi), v); }
  pc = 0x11120faf; continue;
 }
 0x11120faf => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11120fbe); f_11118550(cpu);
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
pub fn f_11120fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120fd0); }
 let mut pc: u32 = 0x11120fd0;
 loop { match pc {
 0x11120fd0 => {
  { let v: u32 = 0x112c9fa0u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11120fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11120fe0); }
 let mut pc: u32 = 0x11120fe0;
 loop { match pc {
 0x11120fe0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x11120fee); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a9278u32; cpu.push(v); }
  cpu.push(0x11120ff9); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1112108c; continue; }
  pc = 0x11121004; continue;
 }
 0x11121004 => {
  { let v: u32 = cpu.r32(0x22cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11121082; continue; }
  pc = 0x1112100e; continue;
 }
 0x1112100e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11121082; continue; }
  pc = 0x11121015; continue;
 }
 0x11121015 => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11121034; continue; }
  pc = 0x11121021; continue;
 }
 0x11121021 => {
  { let v: u8 = 0x0u8; cpu.w8(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11121034 => {
  { let v: u32 = cpu.r32(0x22cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x1112103d; continue;
 }
 0x1112103d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x11121065; continue; }
  pc = 0x11121047; continue;
 }
 0x11121047 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11121061; continue; }
  pc = 0x1112104b; continue;
 }
 0x1112104b => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x11121065; continue; }
  pc = 0x11121057; continue;
 }
 0x11121057 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1112103d; continue; }
  pc = 0x11121061; continue;
 }
 0x11121061 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1112106a; continue;
 }
 0x11121065 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1112106a; continue;
 }
 0x1112106a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11121082 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1112108c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111210a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111210a0); }
 let mut pc: u32 = 0x111210a0;
 loop { match pc {
 0x111210a0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x111210ab); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a9278u32; cpu.push(v); }
  cpu.push(0x111210b6); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111210c8; continue; }
  pc = 0x111210bd; continue;
 }
 0x111210bd => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111210c4); f_110ae0d0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x111210ca; continue; }
  pc = 0x111210c8; continue;
 }
 0x111210c8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x111210ca; continue;
 }
 0x111210ca => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111210d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111210d0); }
 let mut pc: u32 = 0x111210d0;
 loop { match pc {
 0x111210d0 => {
  cpu.push(0x111210d5); f_111210e0(cpu);
  pc = 0x11121100; continue;
 }
 0x11121100 => {
  { let v = 0x11121110u32; cpu.push(v); }
  cpu.push(0x1112110a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111210e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111210e0); }
 let mut pc: u32 = 0x111210e0;
 loop { match pc {
 0x111210e0 => {
  { let v = 0x11187f30u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11187f28u32; cpu.push(v); }
  { let v: u32 = 0x112c9cf0u32; cpu.ecx = v; }
  cpu.push(0x111210fa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121110); }
 let mut pc: u32 = 0x11121110;
 loop { match pc {
 0x11121110 => {
  { let v: u32 = 0x112c9cf0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121120); }
 let mut pc: u32 = 0x11121120;
 loop { match pc {
 0x11121120 => {
  cpu.push(0x11121125); f_11121130(cpu);
  pc = 0x11121160; continue;
 }
 0x11121160 => {
  { let v = 0x11121170u32; cpu.push(v); }
  cpu.push(0x1112116a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121130); }
 let mut pc: u32 = 0x11121130;
 loop { match pc {
 0x11121130 => {
  { let v = 0x11188108u32; cpu.push(v); }
  { let v = 0x111880f8u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111880ecu32; cpu.push(v); }
  { let v: u32 = 0x112ca680u32; cpu.ecx = v; }
  cpu.push(0x11121150); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121170); }
 let mut pc: u32 = 0x11121170;
 loop { match pc {
 0x11121170 => {
  { let v: u32 = 0x112ca680u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121180); }
 let mut pc: u32 = 0x11121180;
 loop { match pc {
 0x11121180 => {
  cpu.push(0x11121185); f_11121190(cpu);
  pc = 0x111211c0; continue;
 }
 0x111211c0 => {
  { let v = 0x111211d0u32; cpu.push(v); }
  cpu.push(0x111211ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121190); }
 let mut pc: u32 = 0x11121190;
 loop { match pc {
 0x11121190 => {
  { let v = 0x234u32; cpu.push(v); }
  { let v = 0x111211f0u32; cpu.push(v); }
  { let v = 0x11187148u32; cpu.push(v); }
  { let v = 0x11173e7cu32; cpu.push(v); }
  { let v = 0x1118814cu32; cpu.push(v); }
  { let v = 0x11188138u32; cpu.push(v); }
  { let v: u32 = 0x112ca0c0u32; cpu.ecx = v; }
  cpu.push(0x111211b8); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111211d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111211d0); }
 let mut pc: u32 = 0x111211d0;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111211d0 => {
  { let v: u8 = cpu.r8(0x112c9a45u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x111211ee; continue; }
  pc = 0x111211dc; continue;
 }
 0x111211dc => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112c9a45u32, v); }
  { let v: u32 = 0x112ca0c0u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x111211ee => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111211f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111211f0); }
 let mut pc: u32 = 0x111211f0;
 loop { match pc {
 0x111211f0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111519fbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x234u32; cpu.push(v); }
  cpu.push(0x11121210); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11121239; continue; }
  pc = 0x11121223; continue;
 }
 0x11121223 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1112122a); f_11121260(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11121239 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121250); }
 let mut pc: u32 = 0x11121250;
 loop { match pc {
 0x11121250 => {
  { let v: u32 = 0x112ca0c0u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121260); }
 let mut pc: u32 = 0x11121260;
 loop { match pc {
 0x11121260 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151a26u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11121286); f_11118260(cpu);
  { let v: u32 = 0x230u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1112129f); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x11157e94u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u8 = 0x1u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1112148d; continue; }
  pc = 0x111212bf; continue;
 }
 0x111212bf => {
  { let v: u32 = 0x1f0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x220u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1d8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x111212e3; continue; }
  pc = 0x111212d8; continue;
 }
 0x111212d8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x111212e0); f_11006df0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x111212e3; continue;
 }
 0x111212e3 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1d4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x224u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xa4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x111212ff); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = 0x1e0u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x218u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi | 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.w32(0x1d0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x1ccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x154u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x158u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1d4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x22cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1dcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x11121391; continue; }
  pc = 0x1112135a; continue;
 }
 0x1112135a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11121364); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ 0xcu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x200u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11121391 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x111213a1; continue; }
  pc = 0x11121397; continue;
 }
 0x11121397 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  pc = 0x1112142a; continue;
 }
 0x111213a1 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x1112146c; continue; }
  pc = 0x111213ad; continue;
 }
 0x111213ad => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x111213b4); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11121422; continue; }
  pc = 0x111213bf; continue;
 }
 0x111213bf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x11121422; continue; }
  pc = 0x111213cc; continue;
 }
 0x111213cc => {
  { let v: u32 = 0x1118fd24u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x111213ef; continue; }
  pc = 0x111213dc; continue;
 }
 0x111213dc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x111213dc; continue; }
  pc = 0x111213ef; continue;
 }
 0x111213ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ 0xcu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x200u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11121422 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  pc = 0x1112142a; continue;
 }
 0x1112142a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1112143f); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1112146c; continue;
 }
 0x1112146c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ 0xcu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x200u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1112148d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111214b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111214b0); }
 let mut pc: u32 = 0x111214b0;
 loop { match pc {
 0x111214b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111214bf); f_11029b30(cpu);
  { let v: u32 = 0x1c0u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111214cd); f_1102df40(cpu);
  { let v: u32 = 0x194u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x111214db); f_1102e300(cpu);
  { let v: u32 = 0x198u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111214e9); f_1102e300(cpu);
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111214f7); f_1102dec0(cpu);
  { let v: u32 = 0x1a0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11121505); f_1102dec0(cpu);
  { let v: u32 = 0x1a4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11121513); f_1102dec0(cpu);
  { let v: u32 = 0x1a8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11121521); f_1102dec0(cpu);
  { let v: u32 = 0x1b4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1112152f); f_1102dec0(cpu);
  { let v: u32 = 0x1b8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1112153d); f_1102dec0(cpu);
  { let v: u32 = 0x1acu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112154b); f_1102dec0(cpu);
  { let v: u32 = 0x1b0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11121559); f_1102dec0(cpu);
  { let v: u32 = 0x1bcu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11121567); f_1102e450(cpu);
  { let v: u32 = 0x1ccu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11121575); f_1102dec0(cpu);
  { let v: u32 = 0x1d0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11121583); f_1102dec0(cpu);
  { let v: u32 = 0x1d4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11121591); f_1102dec0(cpu);
  { let v: u32 = 0x1d8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112159f); f_1102dec0(cpu);
  { let v: u32 = 0x1dcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x111215ad); f_1102dec0(cpu);
  { let v: u32 = 0x1e0u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111215bb); f_1102e450(cpu);
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.edi)), 0x1u32); }
  if !cpu.zf { pc = 0x111215cd; continue; }
  pc = 0x111215c1; continue;
 }
 0x111215c1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111215cd); f_11119f80(cpu);
  pc = 0x111215cd; continue;
 }
 0x111215cd => {
  { let v: u32 = 0x1e4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x111215db); f_1102e450(cpu);
  { let v: u32 = 0x1e8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111215e9); f_1102e450(cpu);
  { let v: u32 = 0x1ecu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111215f7); f_1102e450(cpu);
  { let v: u32 = 0x1f0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11121605); f_1102e130(cpu);
  { let v: u32 = 0x200u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11121613); f_1102dec0(cpu);
  { let v: u32 = 0x204u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11121621); f_1102dec0(cpu);
  { let v: u32 = 0x208u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1112162f); f_1102dec0(cpu);
  { let v: u32 = 0x20cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1112163d); f_1102df40(cpu);
  { let v: u32 = 0x218u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112164b); f_1102dec0(cpu);
  { let v: u32 = 0x21cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11121659); f_1102dec0(cpu);
  { let v: u32 = 0x220u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11121667); f_1102dec0(cpu);
  { let v: u32 = 0x224u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11121675); f_1102dec0(cpu);
  { let v: u32 = 0x228u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11121683); f_1102dec0(cpu);
  { let v: u32 = 0x22cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11121691); f_1102dec0(cpu);
  { let v: u32 = cpu.add32(cpu.esi, 0x230u32); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1112169f); f_1102e450(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111216b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111216b0); }
 let mut pc: u32 = 0x111216b0;
 loop { match pc {
 0x111216b0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x111216b8); f_111216d0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x111216c8; continue; }
  pc = 0x111216bf; continue;
 }
 0x111216bf => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111216c5); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x111216c8; continue;
 }
 0x111216c8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111216d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111216d0); }
 let mut pc: u32 = 0x111216d0;
 loop { match pc {
 0x111216d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151a38u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x230u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1112172f; continue; }
  pc = 0x11121700; continue;
 }
 0x11121700 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x11121725; continue; }
  pc = 0x11121709; continue;
 }
 0x11121709 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11121725; continue; }
  pc = 0x1112170d; continue;
 }
 0x1112170d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1112171c; continue; }
  pc = 0x11121713; continue;
 }
 0x11121713 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11121719); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1112171c; continue;
 }
 0x1112171c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11121722); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11121725; continue;
 }
 0x11121725 => {
  { let v: u32 = 0x0u32; cpu.w32(0x230u32.wrapping_add(cpu.edi), v); }
  pc = 0x1112172f; continue;
 }
 0x1112172f => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1112173e); f_11118550(cpu);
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
pub fn f_11121750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121750); }
 let mut pc: u32 = 0x11121750;
 loop { match pc {
 0x11121750 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1d4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x22cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1dcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121770); }
 let mut pc: u32 = 0x11121770;
 loop { match pc {
 0x11121770 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x111217a9; continue; }
  pc = 0x11121780; continue;
 }
 0x11121780 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x111217a9; continue; }
  pc = 0x11121788; continue;
 }
 0x11121788 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1112179d; continue; }
  pc = 0x1112178d; continue;
 }
 0x1112178d => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1112179a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1112179d; continue;
 }
 0x1112179d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111217a5); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x111217bb; continue;
 }
 0x111217a9 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111217b6); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x111217bb; continue;
 }
 0x111217bb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x111217c1); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x111217cc); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11121810; continue; }
  pc = 0x111217d3; continue;
 }
 0x111217d3 => {
  { let v: u32 = cpu.r32(0x230u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x230u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11121810; continue; }
  pc = 0x111217e3; continue;
 }
 0x111217e3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11121810; continue; }
  pc = 0x111217ea; continue;
 }
 0x111217ea => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111217f6); f_110fdf30(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11121810; continue; }
  pc = 0x111217fa; continue;
 }
 0x111217fa => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11121809); f_110019e0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11121810); f_110febf0(cpu);
  pc = 0x11121810; continue;
 }
 0x11121810 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121820); }
 let mut pc: u32 = 0x11121820;
 loop { match pc {
 0x11121820 => {
  cpu.push(0x11121825); f_11121830(cpu);
  pc = 0x11121850; continue;
 }
 0x11121850 => {
  { let v = 0x11121860u32; cpu.push(v); }
  cpu.push(0x1112185a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121830); }
 let mut pc: u32 = 0x11121830;
 loop { match pc {
 0x11121830 => {
  { let v = 0x11188208u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b07cu32; cpu.push(v); }
  { let v: u32 = 0x112cac68u32; cpu.ecx = v; }
  cpu.push(0x1112184a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121860); }
 let mut pc: u32 = 0x11121860;
 loop { match pc {
 0x11121860 => {
  { let v: u32 = 0x112cac68u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121870); }
 let mut pc: u32 = 0x11121870;
 loop { match pc {
 0x11121870 => {
  cpu.push(0x11121875); f_11121880(cpu);
  pc = 0x111218b0; continue;
 }
 0x111218b0 => {
  { let v = 0x111218c0u32; cpu.push(v); }
  cpu.push(0x111218ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121880); }
 let mut pc: u32 = 0x11121880;
 loop { match pc {
 0x11121880 => {
  { let v = 0x11188240u32; cpu.push(v); }
  { let v = 0x1118822cu32; cpu.push(v); }
  { let v = 0x11188228u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11188220u32; cpu.push(v); }
  { let v: u32 = 0x112cb138u32; cpu.ecx = v; }
  cpu.push(0x111218a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111218c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111218c0); }
 let mut pc: u32 = 0x111218c0;
 loop { match pc {
 0x111218c0 => {
  { let v: u32 = 0x112cb138u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111218d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111218d0); }
 let mut pc: u32 = 0x111218d0;
 loop { match pc {
 0x111218d0 => {
  cpu.push(0x111218d5); f_111218e0(cpu);
  pc = 0x11121910; continue;
 }
 0x11121910 => {
  { let v = 0x11121920u32; cpu.push(v); }
  cpu.push(0x1112191a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111218e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111218e0); }
 let mut pc: u32 = 0x111218e0;
 loop { match pc {
 0x111218e0 => {
  { let v = 0x1118827cu32; cpu.push(v); }
  { let v = 0x11188274u32; cpu.push(v); }
  { let v = 0x1116b60cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118826cu32; cpu.push(v); }
  { let v: u32 = 0x112caf68u32; cpu.ecx = v; }
  cpu.push(0x11121900); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121920); }
 let mut pc: u32 = 0x11121920;
 loop { match pc {
 0x11121920 => {
  { let v: u32 = 0x112caf68u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121930); }
 let mut pc: u32 = 0x11121930;
 loop { match pc {
 0x11121930 => {
  cpu.push(0x11121935); f_11121940(cpu);
  pc = 0x11121960; continue;
 }
 0x11121960 => {
  { let v = 0x11121970u32; cpu.push(v); }
  cpu.push(0x1112196a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121940); }
 let mut pc: u32 = 0x11121940;
 loop { match pc {
 0x11121940 => {
  { let v = 0x111882b4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111882a8u32; cpu.push(v); }
  { let v: u32 = 0x112cadf8u32; cpu.ecx = v; }
  cpu.push(0x1112195a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121970); }
 let mut pc: u32 = 0x11121970;
 loop { match pc {
 0x11121970 => {
  { let v: u32 = 0x112cadf8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121980); }
 let mut pc: u32 = 0x11121980;
 loop { match pc {
 0x11121980 => {
  cpu.push(0x11121985); f_11121990(cpu);
  pc = 0x111219b0; continue;
 }
 0x111219b0 => {
  { let v = 0x111219c0u32; cpu.push(v); }
  cpu.push(0x111219ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121990); }
 let mut pc: u32 = 0x11121990;
 loop { match pc {
 0x11121990 => {
  { let v = 0x111882dcu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111882d0u32; cpu.push(v); }
  { let v: u32 = 0x112cab88u32; cpu.ecx = v; }
  cpu.push(0x111219aa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111219c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111219c0); }
 let mut pc: u32 = 0x111219c0;
 loop { match pc {
 0x111219c0 => {
  { let v: u32 = 0x112cab88u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111219d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111219d0); }
 let mut pc: u32 = 0x111219d0;
 loop { match pc {
 0x111219d0 => {
  cpu.push(0x111219d5); f_111219e0(cpu);
  pc = 0x11121a10; continue;
 }
 0x11121a10 => {
  { let v = 0x11121a20u32; cpu.push(v); }
  cpu.push(0x11121a1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111219e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111219e0); }
 let mut pc: u32 = 0x111219e0;
 loop { match pc {
 0x111219e0 => {
  { let v = 0x1118830cu32; cpu.push(v); }
  { let v = 0x11188300u32; cpu.push(v); }
  { let v = 0x1116d068u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111882f8u32; cpu.push(v); }
  { let v: u32 = 0x112cb008u32; cpu.ecx = v; }
  cpu.push(0x11121a00); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121a20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121a20); }
 let mut pc: u32 = 0x11121a20;
 loop { match pc {
 0x11121a20 => {
  { let v: u32 = 0x112cb008u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121a30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121a30); }
 let mut pc: u32 = 0x11121a30;
 loop { match pc {
 0x11121a30 => {
  cpu.push(0x11121a35); f_11121a40(cpu);
  pc = 0x11121a60; continue;
 }
 0x11121a60 => {
  { let v = 0x11121a70u32; cpu.push(v); }
  cpu.push(0x11121a6a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121a40); }
 let mut pc: u32 = 0x11121a40;
 loop { match pc {
 0x11121a40 => {
  { let v = 0x11188338u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11173888u32; cpu.push(v); }
  { let v: u32 = 0x112cad08u32; cpu.ecx = v; }
  cpu.push(0x11121a5a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121a70); }
 let mut pc: u32 = 0x11121a70;
 loop { match pc {
 0x11121a70 => {
  { let v: u32 = 0x112cad08u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121a80); }
 let mut pc: u32 = 0x11121a80;
 loop { match pc {
 0x11121a80 => {
  cpu.push(0x11121a85); f_11121a90(cpu);
  pc = 0x11121ab0; continue;
 }
 0x11121ab0 => {
  { let v = 0x11121ac0u32; cpu.push(v); }
  cpu.push(0x11121aba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121a90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121a90); }
 let mut pc: u32 = 0x11121a90;
 loop { match pc {
 0x11121a90 => {
  { let v = 0x11188358u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111738a0u32; cpu.push(v); }
  { let v: u32 = 0x112cada8u32; cpu.ecx = v; }
  cpu.push(0x11121aaa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121ac0); }
 let mut pc: u32 = 0x11121ac0;
 loop { match pc {
 0x11121ac0 => {
  { let v: u32 = 0x112cada8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121ad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121ad0); }
 let mut pc: u32 = 0x11121ad0;
 loop { match pc {
 0x11121ad0 => {
  cpu.push(0x11121ad5); f_11121ae0(cpu);
  pc = 0x11121b10; continue;
 }
 0x11121b10 => {
  { let v = 0x11121b20u32; cpu.push(v); }
  cpu.push(0x11121b1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121ae0); }
 let mut pc: u32 = 0x11121ae0;
 loop { match pc {
 0x11121ae0 => {
  { let v = 0x1118838cu32; cpu.push(v); }
  { let v = 0x11175594u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11188378u32; cpu.push(v); }
  { let v: u32 = 0x112cae48u32; cpu.ecx = v; }
  cpu.push(0x11121b00); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121b20); }
 let mut pc: u32 = 0x11121b20;
 loop { match pc {
 0x11121b20 => {
  { let v: u32 = 0x112cae48u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121b30); }
 let mut pc: u32 = 0x11121b30;
 loop { match pc {
 0x11121b30 => {
  cpu.push(0x11121b35); f_11121b40(cpu);
  pc = 0x11121b70; continue;
 }
 0x11121b70 => {
  { let v = 0x11121b80u32; cpu.push(v); }
  cpu.push(0x11121b7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121b40); }
 let mut pc: u32 = 0x11121b40;
 loop { match pc {
 0x11121b40 => {
  { let v = 0x111883bcu32; cpu.push(v); }
  { let v = 0x1116bef0u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111883b0u32; cpu.push(v); }
  { let v: u32 = 0x112cad58u32; cpu.ecx = v; }
  cpu.push(0x11121b60); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121b80); }
 let mut pc: u32 = 0x11121b80;
 loop { match pc {
 0x11121b80 => {
  { let v: u32 = 0x112cad58u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121b90); }
 let mut pc: u32 = 0x11121b90;
 loop { match pc {
 0x11121b90 => {
  cpu.push(0x11121b95); f_11121ba0(cpu);
  pc = 0x11121bd0; continue;
 }
 0x11121bd0 => {
  { let v = 0x11121be0u32; cpu.push(v); }
  cpu.push(0x11121bda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121ba0); }
 let mut pc: u32 = 0x11121ba0;
 loop { match pc {
 0x11121ba0 => {
  { let v = 0x111883f0u32; cpu.push(v); }
  { let v = 0x111883e4u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111883d8u32; cpu.push(v); }
  { let v: u32 = 0x112cafb8u32; cpu.ecx = v; }
  cpu.push(0x11121bc0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121be0); }
 let mut pc: u32 = 0x11121be0;
 loop { match pc {
 0x11121be0 => {
  { let v: u32 = 0x112cafb8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121bf0); }
 let mut pc: u32 = 0x11121bf0;
 loop { match pc {
 0x11121bf0 => {
  cpu.push(0x11121bf5); f_11121c00(cpu);
  pc = 0x11121c30; continue;
 }
 0x11121c30 => {
  { let v = 0x11121c40u32; cpu.push(v); }
  cpu.push(0x11121c3a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121c00); }
 let mut pc: u32 = 0x11121c00;
 loop { match pc {
 0x11121c00 => {
  { let v = 0x11188454u32; cpu.push(v); }
  { let v = 0x11188448u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118843cu32; cpu.push(v); }
  { let v: u32 = 0x112caec8u32; cpu.ecx = v; }
  cpu.push(0x11121c20); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121c40); }
 let mut pc: u32 = 0x11121c40;
 loop { match pc {
 0x11121c40 => {
  { let v: u32 = 0x112caec8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121c50); }
 let mut pc: u32 = 0x11121c50;
 loop { match pc {
 0x11121c50 => {
  cpu.push(0x11121c55); f_11121c60(cpu);
  pc = 0x11121c90; continue;
 }
 0x11121c90 => {
  { let v = 0x11121ca0u32; cpu.push(v); }
  cpu.push(0x11121c9a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121c60); }
 let mut pc: u32 = 0x11121c60;
 loop { match pc {
 0x11121c60 => {
  { let v = 0x11188484u32; cpu.push(v); }
  { let v = 0x11170cecu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11188474u32; cpu.push(v); }
  { let v: u32 = 0x112cacb8u32; cpu.ecx = v; }
  cpu.push(0x11121c80); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121ca0); }
 let mut pc: u32 = 0x11121ca0;
 loop { match pc {
 0x11121ca0 => {
  { let v: u32 = 0x112cacb8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121cb0); }
 let mut pc: u32 = 0x11121cb0;
 loop { match pc {
 0x11121cb0 => {
  cpu.push(0x11121cb5); f_11121cc0(cpu);
  pc = 0x11121cf0; continue;
 }
 0x11121cf0 => {
  { let v = 0x11121d00u32; cpu.push(v); }
  cpu.push(0x11121cfa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121cc0); }
 let mut pc: u32 = 0x11121cc0;
 loop { match pc {
 0x11121cc0 => {
  { let v = 0x111884b8u32; cpu.push(v); }
  { let v = 0x111884b0u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111884a4u32; cpu.push(v); }
  { let v: u32 = 0x112cabe0u32; cpu.ecx = v; }
  cpu.push(0x11121ce0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121d00); }
 let mut pc: u32 = 0x11121d00;
 loop { match pc {
 0x11121d00 => {
  { let v: u32 = 0x112cabe0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121d10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121d10); }
 let mut pc: u32 = 0x11121d10;
 loop { match pc {
 0x11121d10 => {
  cpu.push(0x11121d15); f_11121d20(cpu);
  pc = 0x11121d40; continue;
 }
 0x11121d40 => {
  { let v = 0x11121d50u32; cpu.push(v); }
  cpu.push(0x11121d4a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121d20); }
 let mut pc: u32 = 0x11121d20;
 loop { match pc {
 0x11121d20 => {
  { let v = 0x111884ecu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111884dcu32; cpu.push(v); }
  { let v: u32 = 0x112caf18u32; cpu.ecx = v; }
  cpu.push(0x11121d3a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121d50); }
 let mut pc: u32 = 0x11121d50;
 loop { match pc {
 0x11121d50 => {
  { let v: u32 = 0x112caf18u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121d60); }
 let mut pc: u32 = 0x11121d60;
 loop { match pc {
 0x11121d60 => {
  cpu.push(0x11121d65); f_11121d70(cpu);
  pc = 0x11121d90; continue;
 }
 0x11121d90 => {
  { let v = 0x11121da0u32; cpu.push(v); }
  cpu.push(0x11121d9a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121d70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121d70); }
 let mut pc: u32 = 0x11121d70;
 loop { match pc {
 0x11121d70 => {
  { let v = 0x1118851cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11188510u32; cpu.push(v); }
  { let v: u32 = 0x112cb088u32; cpu.ecx = v; }
  cpu.push(0x11121d8a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121da0); }
 let mut pc: u32 = 0x11121da0;
 loop { match pc {
 0x11121da0 => {
  { let v: u32 = 0x112cb088u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121db0); }
 let mut pc: u32 = 0x11121db0;
 loop { match pc {
 0x11121db0 => {
  cpu.push(0x11121db5); f_11121dc0(cpu);
  pc = 0x11121df0; continue;
 }
 0x11121df0 => {
  { let v = 0x11121e00u32; cpu.push(v); }
  cpu.push(0x11121dfa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121dc0); }
 let mut pc: u32 = 0x11121dc0;
 loop { match pc {
 0x11121dc0 => {
  { let v = 0x330u32; cpu.push(v); }
  { let v = 0x11121e20u32; cpu.push(v); }
  { let v = 0x112cb188u32; cpu.push(v); }
  { let v = 0x11183420u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11188544u32; cpu.push(v); }
  { let v: u32 = 0x112cb108u32; cpu.ecx = v; }
  cpu.push(0x11121de5); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121e00); }
 let mut pc: u32 = 0x11121e00;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11121e00 => {
  { let v: u8 = cpu.r8(0x112cabd8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11121e1e; continue; }
  pc = 0x11121e0c; continue;
 }
 0x11121e0c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112cabd8u32, v); }
  { let v: u32 = 0x112cb108u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x11121e1e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121e20); }
 let mut pc: u32 = 0x11121e20;
 loop { match pc {
 0x11121e20 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151a5bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x330u32; cpu.push(v); }
  cpu.push(0x11121e40); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11121e69; continue; }
  pc = 0x11121e53; continue;
 }
 0x11121e53 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11121e5a); f_11121e90(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11121e69 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121e80); }
 let mut pc: u32 = 0x11121e80;
 loop { match pc {
 0x11121e80 => {
  { let v: u32 = 0x112cb108u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11121e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11121e90); }
 let mut pc: u32 = 0x11121e90;
 loop { match pc {
 0x11121e90 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151a83u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11121eb6); f_110f65f0(cpu);
  { let v: u32 = 0x324u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x11157f14u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.r32(0x11197120u32), cpu.ebx); }
  if !cpu.zf { pc = 0x1112207a; continue; }
  pc = 0x11121edc; continue;
 }
 0x11121edc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) & 0x7fu8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11121f0e); f_110768b0(cpu);
  { let v: u32 = 0x11188550u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11121f40; continue; }
  pc = 0x11121f1d; continue;
 }
 0x11121f1d => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = 0x11188550u32; cpu.push(v); }
  cpu.push(0x11121f3b); f_11139d8d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x11121f58; continue;
 }
 0x11121f40 => {
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x11121f58; continue;
 }
 0x11121f58 => {
  { let v: u32 = 0x130u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11121fb6); f_11076fe0(cpu);
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x10u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11121ffd); f_110769f0(cpu);
  { let v: u32 = 0x1116df6cu32; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x320u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  if cpu.zf { pc = 0x11122032; continue; }
  pc = 0x11122015; continue;
 }
 0x11122015 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = 0x1116df6cu32; cpu.push(v); }
  cpu.push(0x1112202d); f_11139d8d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x1112203a; continue;
 }
 0x11122032 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1112203a; continue;
 }
 0x1112203a => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11122041); f_1100ba10(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11122048); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x40u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11122066; continue; }
  pc = 0x11122058; continue;
 }
 0x11122058 => {
  { let v = 0x111940b8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11122064); f_110a01f0(cpu);
  pc = 0x11122068; continue;
 }
 0x11122066 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11122068; continue;
 }
 0x11122068 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x4cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1112207a); f_110a26b0(cpu);
  pc = 0x1112207a; continue;
 }
 0x1112207a => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x38u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122090); }
 let mut pc: u32 = 0x11122090;
 loop { match pc {
 0x11122090 => {
  cpu.push(0x11122095); f_111220a0(cpu);
  pc = 0x111220d0; continue;
 }
 0x111220d0 => {
  { let v = 0x111220e0u32; cpu.push(v); }
  cpu.push(0x111220da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111220a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111220a0); }
 let mut pc: u32 = 0x111220a0;
 loop { match pc {
 0x111220a0 => {
  { let v = 0x330u32; cpu.push(v); }
  { let v = 0x11122100u32; cpu.push(v); }
  { let v = 0x112cb190u32; cpu.push(v); }
  { let v = 0x11188544u32; cpu.push(v); }
  { let v = 0x11188564u32; cpu.push(v); }
  { let v = 0x11188558u32; cpu.push(v); }
  { let v: u32 = 0x112cae98u32; cpu.ecx = v; }
  cpu.push(0x111220c8); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111220e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111220e0); }
 let mut pc: u32 = 0x111220e0;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111220e0 => {
  { let v: u8 = cpu.r8(0x112cac32u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x111220fe; continue; }
  pc = 0x111220ec; continue;
 }
 0x111220ec => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112cac32u32, v); }
  { let v: u32 = 0x112cae98u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x111220fe => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122100); }
 let mut pc: u32 = 0x11122100;
 loop { match pc {
 0x11122100 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151a9bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x330u32; cpu.push(v); }
  cpu.push(0x11122121); f_11065bd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11122143; continue; }
  pc = 0x11122134; continue;
 }
 0x11122134 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1112213b); f_11121e90(cpu);
  { let v: u32 = 0x11157f94u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11122143; continue;
 }
 0x11122143 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122160); }
 let mut pc: u32 = 0x11122160;
 loop { match pc {
 0x11122160 => {
  { let v: u32 = 0x112cae98u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122170); }
 let mut pc: u32 = 0x11122170;
 loop { match pc {
 0x11122170 => {
  cpu.push(0x11122175); f_11122180(cpu);
  pc = 0x111221b0; continue;
 }
 0x111221b0 => {
  { let v = 0x111221c0u32; cpu.push(v); }
  cpu.push(0x111221ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122180); }
 let mut pc: u32 = 0x11122180;
 loop { match pc {
 0x11122180 => {
  { let v = 0x330u32; cpu.push(v); }
  { let v = 0x111221e0u32; cpu.push(v); }
  { let v = 0x112cb198u32; cpu.push(v); }
  { let v = 0x11188544u32; cpu.push(v); }
  { let v = 0x11188584u32; cpu.push(v); }
  { let v = 0x11188578u32; cpu.push(v); }
  { let v: u32 = 0x112cac38u32; cpu.ecx = v; }
  cpu.push(0x111221a8); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111221c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111221c0); }
 let mut pc: u32 = 0x111221c0;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111221c0 => {
  { let v: u8 = cpu.r8(0x112cac31u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x111221de; continue; }
  pc = 0x111221cc; continue;
 }
 0x111221cc => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112cac31u32, v); }
  { let v: u32 = 0x112cac38u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x111221de => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111221e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111221e0); }
 let mut pc: u32 = 0x111221e0;
 loop { match pc {
 0x111221e0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151abbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x330u32; cpu.push(v); }
  cpu.push(0x11122201); f_11065bd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11122223; continue; }
  pc = 0x11122214; continue;
 }
 0x11122214 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1112221b); f_11121e90(cpu);
  { let v: u32 = 0x11158014u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11122223; continue;
 }
 0x11122223 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122240); }
 let mut pc: u32 = 0x11122240;
 loop { match pc {
 0x11122240 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11122248); f_110f6610(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x11122258; continue; }
  pc = 0x1112224f; continue;
 }
 0x1112224f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11122255); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x11122258; continue;
 }
 0x11122258 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122260); }
 let mut pc: u32 = 0x11122260;
 loop { match pc {
 0x11122260 => {
  { let v: u32 = 0x112cac38u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122270); }
 let mut pc: u32 = 0x11122270;
 loop { match pc {
 0x11122270 => {
  cpu.push(0x11122275); f_11122280(cpu);
  pc = 0x111222b0; continue;
 }
 0x111222b0 => {
  { let v = 0x111222c0u32; cpu.push(v); }
  cpu.push(0x111222ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122280); }
 let mut pc: u32 = 0x11122280;
 loop { match pc {
 0x11122280 => {
  { let v = 0x3f4u32; cpu.push(v); }
  { let v = 0x111222e0u32; cpu.push(v); }
  { let v = 0x11188160u32; cpu.push(v); }
  { let v = 0x11188544u32; cpu.push(v); }
  { let v = 0x111885a0u32; cpu.push(v); }
  { let v = 0x11188598u32; cpu.push(v); }
  { let v: u32 = 0x112cb0d8u32; cpu.ecx = v; }
  cpu.push(0x111222a8); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111222c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111222c0); }
 let mut pc: u32 = 0x111222c0;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111222c0 => {
  { let v: u8 = cpu.r8(0x112cac30u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x111222de; continue; }
  pc = 0x111222cc; continue;
 }
 0x111222cc => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112cac30u32, v); }
  { let v: u32 = 0x112cb0d8u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x111222de => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111222e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111222e0); }
 let mut pc: u32 = 0x111222e0;
 loop { match pc {
 0x111222e0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151adbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x3f4u32; cpu.push(v); }
  cpu.push(0x11122300); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11122329; continue; }
  pc = 0x11122313; continue;
 }
 0x11122313 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1112231a); f_11122350(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11122329 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122340); }
 let mut pc: u32 = 0x11122340;
 loop { match pc {
 0x11122340 => {
  { let v: u32 = 0x112cb0d8u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122350); }
 let mut pc: u32 = 0x11122350;
 loop { match pc {
 0x11122350 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151b4bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11122377); f_11121e90(cpu);
  { let v: u32 = 0x330u32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111534d0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x111223a3); f_11006e90(cpu);
  { let v: u32 = 0x340u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x3u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111534d0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x111223c7); f_11006e90(cpu);
  { let v: u32 = 0x374u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x111223df); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x378u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x111223fd); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x37cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x380u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x384u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x388u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x38cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x390u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x394u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x398u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x39cu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x6u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3a0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3a4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3a8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x3acu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.ecx = v; }
  pc = 0x1112245b; continue;
 }
 0x1112245b => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1112245b; continue; }
  pc = 0x11122469; continue;
 }
 0x11122469 => {
  { let v: u32 = 0x11158094u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1112262c; continue; }
  pc = 0x1112247c; continue;
 }
 0x1112247c => {
  { let v: u32 = 0x1u32; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x388u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x390u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3a0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3a4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x3a8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x394u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x398u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x39cu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1112251b); f_11006e90(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x340u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x11122527); f_11006e90(cpu);
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x354u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp | 0x40800u32; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x358u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x35cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x360u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x364u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x42960000u32; cpu.w32(0x36cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3e4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3e0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3ecu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3f0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3e8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0xacu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf32(0xa0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x9cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x98u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153874u32); cpu.set_st(0, v); }
  cpu.push(0x111225c4); f_11139dc4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x447a0000u32; cpu.w32(0x154u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x44960000u32; cpu.w32(0x368u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x42200000u32; cpu.w32(0x350u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.ecx = v; }
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111225f9); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x7u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11122617; continue; }
  pc = 0x11122609; continue;
 }
 0x11122609 => {
  { let v = 0x112cac68u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11122615); f_110a01f0(cpu);
  pc = 0x11122619; continue;
 }
 0x11122617 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11122619; continue;
 }
 0x11122619 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1112262c); f_110a26b0(cpu);
  pc = 0x1112262c; continue;
 }
 0x1112262c => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122650); }
 let mut pc: u32 = 0x11122650;
 loop { match pc {
 0x11122650 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11122658); f_11122670(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x11122668; continue; }
  pc = 0x1112265f; continue;
 }
 0x1112265f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11122665); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x11122668; continue;
 }
 0x11122668 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122670); }
 let mut pc: u32 = 0x11122670;
 loop { match pc {
 0x11122670 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151b92u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x378u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = 0x3u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111226ce; continue; }
  pc = 0x111226a3; continue;
 }
 0x111226a3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x111226c8; continue; }
  pc = 0x111226ac; continue;
 }
 0x111226ac => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x111226c8; continue; }
  pc = 0x111226b0; continue;
 }
 0x111226b0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x111226bf; continue; }
  pc = 0x111226b6; continue;
 }
 0x111226b6 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111226bc); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x111226bf; continue;
 }
 0x111226bf => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111226c5); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x111226c8; continue;
 }
 0x111226c8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x378u32.wrapping_add(cpu.edi), v); }
  pc = 0x111226ce; continue;
 }
 0x111226ce => {
  { let v: u32 = cpu.r32(0x374u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x11122708; continue; }
  pc = 0x111226dd; continue;
 }
 0x111226dd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x11122702; continue; }
  pc = 0x111226e6; continue;
 }
 0x111226e6 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x11122702; continue; }
  pc = 0x111226ea; continue;
 }
 0x111226ea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x111226f9; continue; }
  pc = 0x111226f0; continue;
 }
 0x111226f0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111226f6); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x111226f9; continue;
 }
 0x111226f9 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111226ff); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11122702; continue;
 }
 0x11122702 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x374u32.wrapping_add(cpu.edi), v); }
  pc = 0x11122708; continue;
 }
 0x11122708 => {
  { let v: u32 = cpu.r32(0x34cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x340u32.wrapping_add(cpu.edi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1112272e; continue; }
  pc = 0x11122723; continue;
 }
 0x11122723 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1112272b); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1112272e; continue;
 }
 0x1112272e => {
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x330u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x11122776; continue; }
  pc = 0x11122744; continue;
 }
 0x11122744 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x1112275b; continue; }
  pc = 0x1112274b; continue;
 }
 0x1112274b => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edx)), cpu.eax); }
  if !cpu.zf { pc = 0x11122755; continue; }
  pc = 0x11122750; continue;
 }
 0x11122750 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11122773; continue;
 }
 0x11122755 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1112275b; continue;
 }
 0x1112275b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x11122773; continue;
 }
 0x11122773 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11122776; continue;
 }
 0x11122776 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11122785); f_110f0460(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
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
pub fn f_111227a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111227a0); }
 let mut pc: u32 = 0x111227a0;
 loop { match pc {
 0x111227a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x6cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x111227b0); f_110768b0(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111227ba); f_1108a0e0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1112292f; continue; }
  pc = 0x111227c7; continue;
 }
 0x111227c7 => {
  { cpu.sub32(cpu.edi, cpu.esi); }
  if cpu.zf { pc = 0x1112291c; continue; }
  pc = 0x111227cf; continue;
 }
 0x111227cf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x111227d5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112cb108u32; cpu.push(v); }
  cpu.push(0x111227e0); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1112291c; continue; }
  pc = 0x111227eb; continue;
 }
 0x111227eb => {
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x44u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1112291c; continue; }
  pc = 0x111227fc; continue;
 }
 0x111227fc => {
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x48u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1112291c; continue; }
  pc = 0x1112280d; continue;
 }
 0x1112280d => {
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4cu32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1112291c; continue; }
  pc = 0x1112281e; continue;
 }
 0x1112281e => {
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x50u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x1112291c; continue; }
  pc = 0x1112282f; continue;
 }
 0x1112282f => {
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x54u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x1112291c; continue; }
  pc = 0x11122840; continue;
 }
 0x11122840 => {
  { let v = cpu.rf32(0x4cu32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x58u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x1112291c; continue; }
  pc = 0x11122851; continue;
 }
 0x11122851 => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x320u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x324u32.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x48u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111228e6); f_11076d90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1a4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x1112291c; continue;
 }
 0x1112291c => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11122922); f_1108a0e0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if !cpu.zf { pc = 0x111227c7; continue; }
  pc = 0x1112292f; continue;
 }
 0x1112292f => {
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x111885b0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x320u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x11122946); f_110772b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11122968; continue; }
  pc = 0x1112294a; continue;
 }
 0x1112294a => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3a0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3a4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3a8u32.wrapping_add(cpu.esi), v); }
  pc = 0x11122968; continue;
 }
 0x11122968 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x394u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x388u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x3a0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3a0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x3a4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3a4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x3a8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3a8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xacu32.wrapping_add(cpu.edx)); cpu.push(0x11122a4a); cpu.call(t);
  { let v: u32 = cpu.r32(0x154u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x158u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153388u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11122a78; continue; }
  pc = 0x11122a72; continue;
 }
 0x11122a72 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x11122a78; continue;
 }
 0x11122a78 => {
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11122a94; continue; }
  pc = 0x11122a8e; continue;
 }
 0x11122a8e => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x11122a94; continue;
 }
 0x11122a94 => {
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11122ab0; continue; }
  pc = 0x11122aaa; continue;
 }
 0x11122aaa => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x11122ab0; continue;
 }
 0x11122ab0 => {
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11122acc; continue; }
  pc = 0x11122ac6; continue;
 }
 0x11122ac6 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x11122acc; continue;
 }
 0x11122acc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x30u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x370u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x111532ecu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3acu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532ecu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x3b0u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3b4u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x3b8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x3bcu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3c0u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x3c4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x3c8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x3ccu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x3d0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x3d4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3d8u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.r32(0x3dcu32.wrapping_add(cpu.esi)), cpu.ebx); }
  if cpu.zf { pc = 0x11122bf4; continue; }
  pc = 0x11122be1; continue;
 }
 0x11122be1 => {
  { let v = 0x42800000u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11122bed); f_11077770(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x58u32.wrapping_add(cpu.eax)); cpu.push(0x11122bf4); cpu.call(t);
  pc = 0x11122bf4; continue;
 }
 0x11122bf4 => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x380u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x384u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x37cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x11122c59); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122c70); }
 let mut pc: u32 = 0x11122c70;
 loop { match pc {
 0x11122c70 => {
  { let v: u32 = 0x0u32; cpu.w32(0xa4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x3dcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122c90); }
 let mut pc: u32 = 0x11122c90;
 loop { match pc {
 0x11122c90 => {
  { let v: u32 = 0x3u32; cpu.w32(0xa4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x3dcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122cb0); }
 let mut pc: u32 = 0x11122cb0;
 loop { match pc {
 0x11122cb0 => {
  { let v: u32 = 0x1u32; cpu.w32(0x3f0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122cc0); }
 let mut pc: u32 = 0x11122cc0;
 loop { match pc {
 0x11122cc0 => {
  { let v: u32 = 0x1u32; cpu.w32(0x3e0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122cd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122cd0); }
 let mut pc: u32 = 0x11122cd0;
 loop { match pc {
 0x11122cd0 => {
  { let v: u32 = 0x0u32; cpu.w32(0x3e0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122ce0); }
 let mut pc: u32 = 0x11122ce0;
 loop { match pc {
 0x11122ce0 => {
  { let v: u32 = 0x1u32; cpu.w32(0x3ecu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122cf0); }
 let mut pc: u32 = 0x11122cf0;
 loop { match pc {
 0x11122cf0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11122d41; continue; }
  pc = 0x11122d08; continue;
 }
 0x11122d08 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11122d41; continue; }
  pc = 0x11122d0f; continue;
 }
 0x11122d0f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11122d22; continue; }
  pc = 0x11122d13; continue;
 }
 0x11122d13 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11122d1f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11122d22; continue;
 }
 0x11122d22 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11122d2f); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x11122d69; continue;
 }
 0x11122d41 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11122d4d); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11122d69; continue;
 }
 0x11122d69 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x388u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x390u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122d90); }
 let mut pc: u32 = 0x11122d90;
 loop { match pc {
 0x11122d90 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11122de1; continue; }
  pc = 0x11122da8; continue;
 }
 0x11122da8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11122de1; continue; }
  pc = 0x11122daf; continue;
 }
 0x11122daf => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11122dc2; continue; }
  pc = 0x11122db3; continue;
 }
 0x11122db3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11122dbf); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11122dc2; continue;
 }
 0x11122dc2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11122dcf); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x11122e09; continue;
 }
 0x11122de1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11122ded); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11122e09; continue;
 }
 0x11122e09 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x394u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x398u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x39cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122e30); }
 let mut pc: u32 = 0x11122e30;
 loop { match pc {
 0x11122e30 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x3e8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x3e4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11122e78; continue; }
  pc = 0x11122e52; continue;
 }
 0x11122e52 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x11122e78; continue; }
  pc = 0x11122e59; continue;
 }
 0x11122e59 => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x11122e6c; continue; }
  pc = 0x11122e5d; continue;
 }
 0x11122e5d => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11122e69); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11122e6c; continue;
 }
 0x11122e6c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11122e74); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11122e8c; continue;
 }
 0x11122e78 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11122e84); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x11122e8c; continue;
 }
 0x11122e8c => {
  { let v: u32 = cpu.ebx.wrapping_add(0x374u32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11122eb2; continue; }
  pc = 0x11122e96; continue;
 }
 0x11122e96 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11122e9f); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11122eb2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11122f0d; continue; }
  pc = 0x11122eb8; continue;
 }
 0x11122eb8 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x11122f4d; continue; }
  pc = 0x11122ec0; continue;
 }
 0x11122ec0 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11122ec7); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x11122f0d; continue; }
  pc = 0x11122ecf; continue;
 }
 0x11122ecf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11122f0d; continue; }
  pc = 0x11122ed8; continue;
 }
 0x11122ed8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11122ef4; continue; }
  pc = 0x11122ee4; continue;
 }
 0x11122ee4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11122ee4; continue; }
  pc = 0x11122ef4; continue;
 }
 0x11122ef4 => {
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
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11122f0d => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11122f27); f_11116d20(cpu);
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
  pc = 0x11122f4d; continue;
 }
 0x11122f4d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122f60); }
 let mut pc: u32 = 0x11122f60;
 loop { match pc {
 0x11122f60 => {
  { let v: u32 = 0x1u32; cpu.w32(0x3e8u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122f70); }
 let mut pc: u32 = 0x11122f70;
 loop { match pc {
 0x11122f70 => {
  { let v: u32 = cpu.r32(0x3e4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122f80); }
 let mut pc: u32 = 0x11122f80;
 loop { match pc {
 0x11122f80 => {
  { let v: u32 = cpu.r32(0x3e8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122f90); }
 let mut pc: u32 = 0x11122f90;
 loop { match pc {
 0x11122f90 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11122fdf; continue; }
  pc = 0x11122f9d; continue;
 }
 0x11122f9d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x834u32; cpu.esi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.esi); cpu.ebx = v; }
  pc = 0x11122fab; continue;
 }
 0x11122fab => {
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v = cpu.st(0) - cpu.rf32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x111531fcu32); cpu.set_st(0, v); }
  cpu.push(0x11122fc5); f_11139dc4(cpu);
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffff804u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x840u32); }
  if (cpu.sf != cpu.of) { pc = 0x11122fab; continue; }
  pc = 0x11122fdc; continue;
 }
 0x11122fdc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x11122fdf; continue;
 }
 0x11122fdf => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11122ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11122ff0); }
 let mut pc: u32 = 0x11122ff0;
 loop { match pc {
 0x11122ff0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0x11196a80u32); cpu.push(0x11123019); cpu.call(t);
  { let v: u32 = cpu.r32(0x320u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1112303d; continue; }
  pc = 0x11123026; continue;
 }
 0x11123026 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196a80u32); cpu.push(0x11123030); cpu.call(t);
  { let v: u32 = cpu.r32(0x320u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x11123026; continue; }
  pc = 0x1112303d; continue;
 }
 0x1112303d => {
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11123054; continue; }
  pc = 0x11123047; continue;
 }
 0x11123047 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196a80u32); cpu.push(0x11123051); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11123054; continue;
 }
 0x11123054 => {
  { let v: u32 = 0x0u32; cpu.w32(0x168u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x164u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  cpu.push(0x11123073); f_11139dc4(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0x11196a64u32); cpu.push(0x111230b3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x38u8); }
  if cpu.zf { pc = 0x11123133; continue; }
  pc = 0x111230ba; continue;
 }
 0x111230ba => {
  { let v: u32 = cpu.eax; cpu.w32(0x164u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x168u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x88u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0x11196a64u32); cpu.push(0x111230f3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x38u8); }
  if cpu.zf { pc = 0x11123133; continue; }
  pc = 0x111230fa; continue;
 }
 0x111230fa => {
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x168u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x88u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0x11196a64u32); cpu.push(0x11123122); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x38u8); }
  if cpu.zf { pc = 0x11123133; continue; }
  pc = 0x11123129; continue;
 }
 0x11123129 => {
  { let v: u32 = 0x3u32; cpu.w32(0x168u32.wrapping_add(cpu.esi), v); }
  pc = 0x11123133; continue;
 }
 0x11123133 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1112313a); f_11076e30(cpu);
  { let v: u32 = cpu.r32(0x320u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11123155; continue; }
  pc = 0x11123144; continue;
 }
 0x11123144 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1112314b); f_11076e30(cpu);
  { let v: u32 = cpu.r32(0x320u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x11123144; continue; }
  pc = 0x11123155; continue;
 }
 0x11123155 => {
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11123188; continue; }
  pc = 0x1112315f; continue;
 }
 0x1112315f => {
  cpu.push(0x11123164); f_11076e30(cpu);
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x168u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x168u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x164u32.wrapping_add(cpu.edx), v); }
  pc = 0x11123188; continue;
 }
 0x11123188 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11123190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11123190); }
 let mut pc: u32 = 0x11123190;
 loop { match pc {
 0x11123190 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11123267; continue; }
  pc = 0x111231a6; continue;
 }
 0x111231a6 => {
  { let v = cpu.rf32(0x111a8288u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x111a8210u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11123267; continue; }
  pc = 0x111231bd; continue;
 }
 0x111231bd => {
  cpu.push(0x111231c2); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111231de); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532fcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153204u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11123200); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532fcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153204u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x111a828cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153324u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x111a828cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153324u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x111a828cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153394u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x68u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x6cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x70u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x11123267; continue;
 }
 0x11123267 => {
  { cpu.and8(cpu.r8(0x164u32.wrapping_add(cpu.esi)), 0x8u8); }
  if cpu.zf { pc = 0x111232e3; continue; }
  pc = 0x11123270; continue;
 }
 0x11123270 => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v = 0x6u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edi = v; }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x168u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x48u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111232e3); f_11077bc0(cpu);
  pc = 0x111232e3; continue;
 }
 0x111232e3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111232f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111232f0); }
 let mut pc: u32 = 0x111232f0;
 loop { match pc {
 0x111232f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151c12u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x114u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x111235e9; continue; }
  pc = 0x11123322; continue;
 }
 0x11123322 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x111235e9; continue; }
  pc = 0x1112332c; continue;
 }
 0x1112332c => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11123334); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1112333b); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11123b0d; continue; }
  pc = 0x11123349; continue;
 }
 0x11123349 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1112334f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x1112335a); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11123b0d; continue; }
  pc = 0x11123365; continue;
 }
 0x11123365 => {
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x1112379d; continue; }
  pc = 0x11123373; continue;
 }
 0x11123373 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x11123b0d; continue; }
  pc = 0x11123393; continue;
 }
 0x11123393 => {
  { cpu.sub32(cpu.r32(0x3e0u32.wrapping_add(cpu.ebx)), cpu.ebp); }
  if !cpu.zf { pc = 0x11123b0d; continue; }
  pc = 0x1112339f; continue;
 }
 0x1112339f => {
  { let v = cpu.rf32(0xa0u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.rf32(0x9cu32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.rf32(0x98u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x111233dd; continue;
 }
 0x111233dd => {
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x111233ed; continue;
 }
 0x111233ed => {
  { let v = (cpu.r32(0x40u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.st(0) + cpu.rf32(0x90u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.rf64(0x11153388u32); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); }
  { let v = cpu.rf64(0x11153388u32); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xa4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { let v = cpu.rf64(0xa4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce594u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x11123485; continue; }
  pc = 0x11123459; continue;
 }
 0x11123459 => {
  { let v = cpu.rf32(0x112ce588u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11123485; continue;
 }
 0x11123485 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ebp; cpu.edx = v; }
  { let v = 0x11188608u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2010001u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x64u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x78u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2cu32); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x78u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x50u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11123522); f_11089400(cpu);
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x111235ba; continue; }
  pc = 0x1112353d; continue;
 }
 0x1112353d => {
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x111235ba; continue; }
  pc = 0x11123545; continue;
 }
 0x11123545 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11156148u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x111885f0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x2010001u32; cpu.push(v); }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x2cu32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x104u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11123596); f_11089400(cpu);
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x111235fe; continue; }
  pc = 0x111235ba; continue;
 }
 0x111235ba => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1eu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x168u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x111233ed; continue; }
  pc = 0x111235d0; continue;
 }
 0x111235d0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x64u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x111233dd; continue; }
  pc = 0x111235e4; continue;
 }
 0x111235e4 => {
  pc = 0x11123b0d; continue;
 }
 0x111235e9 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111235f6); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11123b0d; continue;
 }
 0x111235fe => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x11123622); cpu.call(t);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x35cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x360u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x364u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1112363d); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1112365d; continue; }
  pc = 0x1112364f; continue;
 }
 0x1112364f => {
  { let v = 0x112caf68u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1112365b); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1112365d; continue;
 }
 0x1112365d => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp | 0xffffffffu32; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebp; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x111236b1; continue; }
  pc = 0x1112366e; continue;
 }
 0x1112366e => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11123675); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1112369e; continue; }
  pc = 0x1112368d; continue;
 }
 0x1112368d => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1112369a); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x111236a0; continue;
 }
 0x1112369e => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x111236a0; continue;
 }
 0x111236a0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x130u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x111236b1); f_11028600(cpu);
  pc = 0x111236b1; continue;
 }
 0x111236b1 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x6cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111236bb); f_1109d4a0(cpu);
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x111236d3); f_110287d0(cpu);
  { let v: u32 = 0x74u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111236e7); f_11001840(cpu);
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111236f7); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11123703); f_110a21f0(cpu);
  { let v: u32 = cpu.r32(0x3e4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11123721; continue; }
  pc = 0x1112370d; continue;
 }
 0x1112370d => {
  { let v: u32 = cpu.r32(0x374u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11123721); f_110fef40(cpu);
  pc = 0x11123721; continue;
 }
 0x11123721 => {
  { let v: u32 = cpu.r32(0x3dcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1112378b; continue; }
  pc = 0x1112372b; continue;
 }
 0x1112372b => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11123732); f_11079d10(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = 0x111885e0u32; cpu.push(v); }
  cpu.push(0x11123751); f_11001900(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x54u32.wrapping_add(cpu.eax)); cpu.push(0x11123758); cpu.call(t);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = 0x111885d4u32; cpu.push(v); }
  cpu.push(0x11123777); f_11001900(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x54u32.wrapping_add(cpu.edx)); cpu.push(0x1112377e); cpu.call(t);
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1112378b); f_110768b0(cpu);
  pc = 0x1112378b; continue;
 }
 0x1112378b => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x330u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  cpu.push(0x11123798); f_11006e90(cpu);
  pc = 0x11123b0d; continue;
 }
 0x1112379d => {
  { let v: u32 = 0x330u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111237a9); f_11006e90(cpu);
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x34cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x340u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x111237da; continue; }
  pc = 0x111237bf; continue;
 }
 0x111237bf => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x111237cb; continue; }
  pc = 0x111237c3; continue;
 }
 0x111237c3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111237cb); f_11006df0(cpu);
  pc = 0x111237cb; continue;
 }
 0x111237cb => {
  { cpu.sub32(cpu.edi, cpu.ebp); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x111237da; continue; }
  pc = 0x111237d2; continue;
 }
 0x111237d2 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111237da); f_1100c940(cpu);
  pc = 0x111237da; continue;
 }
 0x111237da => {
  { let v: u32 = cpu.r32(0x3dcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11123846; continue; }
  pc = 0x111237e4; continue;
 }
 0x111237e4 => {
  { let v: u32 = 0xeu32; cpu.w32(0xa4u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x11123846; continue; }
  pc = 0x111237f0; continue;
 }
 0x111237f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = 0x111885c4u32; cpu.push(v); }
  cpu.push(0x1112380e); f_11001900(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x54u32.wrapping_add(cpu.eax)); cpu.push(0x11123815); cpu.call(t);
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = 0x111885b8u32; cpu.push(v); }
  cpu.push(0x11123833); f_11001900(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x54u32.wrapping_add(cpu.edx)); cpu.push(0x1112383a); cpu.call(t);
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x11123846); f_110768b0(cpu);
  pc = 0x11123846; continue;
 }
 0x11123846 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1112384d); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0x4u32; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11123871; continue; }
  pc = 0x11123863; continue;
 }
 0x11123863 => {
  { let v = 0x112cb138u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1112386f); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x11123871; continue;
 }
 0x11123871 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x111238c5; continue; }
  pc = 0x11123882; continue;
 }
 0x11123882 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11123889); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x5u32; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111238b2; continue; }
  pc = 0x111238a1; continue;
 }
 0x111238a1 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x111238ae); f_11028fc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x111238b4; continue;
 }
 0x111238b2 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x111238b4; continue;
 }
 0x111238b4 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x130u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x111238c5); f_11028600(cpu);
  pc = 0x111238c5; continue;
 }
 0x111238c5 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x6cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111238cf); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x6u32; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x111238eb; continue; }
  pc = 0x111238e2; continue;
 }
 0x111238e2 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111238eb); f_11028600(cpu);
  pc = 0x111238eb; continue;
 }
 0x111238eb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x111238ff; continue; }
  pc = 0x111238f5; continue;
 }
 0x111238f5 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111238ff); f_11028600(cpu);
  pc = 0x111238ff; continue;
 }
 0x111238ff => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x11123914); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1112392b); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x378u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x378u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11123a03; continue; }
  pc = 0x1112393f; continue;
 }
 0x1112393f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11123a03; continue; }
  pc = 0x1112394a; continue;
 }
 0x1112394a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11123998; continue; }
  pc = 0x11123951; continue;
 }
 0x11123951 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11123958); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x7u32; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11123981; continue; }
  pc = 0x11123970; continue;
 }
 0x11123970 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1112397d); f_11028fc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x11123983; continue;
 }
 0x11123981 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11123983; continue;
 }
 0x11123983 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x130u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x11123998); f_11028600(cpu);
  pc = 0x11123998; continue;
 }
 0x11123998 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x6cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111239a2); f_1109d3d0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x8u32; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x111239be; continue; }
  pc = 0x111239b5; continue;
 }
 0x111239b5 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111239be); f_11028600(cpu);
  pc = 0x111239be; continue;
 }
 0x111239be => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x111239d3; continue; }
  pc = 0x111239c8; continue;
 }
 0x111239c8 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111239d3); f_11028600(cpu);
  pc = 0x111239d3; continue;
 }
 0x111239d3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x111239e8); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11123a03); f_11006f10(cpu);
  pc = 0x11123a03; continue;
 }
 0x11123a03 => {
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x11123a0f); f_110a21f0(cpu);
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x388u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x54u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x328u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.st(0); cpu.wf32(0x58u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x324u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x32cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x20000u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x160u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0xacu32.wrapping_add(cpu.edx)); cpu.push(0x11123b0d); cpu.call(t);
  pc = 0x11123b0d; continue;
 }
 0x11123b0d => {
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x120u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11123b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11123b30); }
 let mut pc: u32 = 0x11123b30;
 loop { match pc {
 0x11123b30 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x11123b63; continue; }
  pc = 0x11123b3f; continue;
 }
 0x11123b3f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x11123b63; continue; }
  pc = 0x11123b46; continue;
 }
 0x11123b46 => {
  { let v: u32 = cpu.r32(0x3dcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11123b69; continue; }
  pc = 0x11123b53; continue;
 }
 0x11123b53 => {
  { let v: u32 = cpu.ecx | 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xeu32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xfu32.wrapping_add(cpu.eax), v); }
  pc = 0x11123b63; continue;
 }
 0x11123b63 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11123b69 => {
  { let v: u32 = cpu.ecx | 0x20u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0xeu32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153370u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x360u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r8(0xfu32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153308u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x35cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r8(0x10u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xacu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11158174u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x364u32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x11123bd8; continue; }
  pc = 0x11123bd0; continue;
 }
 0x11123bd0 => {
  { cpu.sub32(cpu.r32(0x3f0u32.wrapping_add(cpu.esi)), cpu.edx); }
  if !cpu.zf { pc = 0x11123bde; continue; }
  pc = 0x11123bd8; continue;
 }
 0x11123bd8 => {
  { let v: u32 = cpu.edx; cpu.w32(0x364u32.wrapping_add(cpu.esi), v); }
  pc = 0x11123bde; continue;
 }
 0x11123bde => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ecx)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153ee0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf32(0x838u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11123c08); f_110dd7e0(cpu);
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0x35cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x35cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11123c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11123c30); }
 let mut pc: u32 = 0x11123c30;
 loop { match pc {
 0x11123c30 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151c2bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x180u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x3dcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111246bc; continue; }
  pc = 0x11123cd9; continue;
 }
 0x11123cd9 => {
  { let v = cpu.rf32(0x360u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532ecu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x354u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x358u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532ecu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x35cu32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x350u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x358u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11123d2a; continue; }
  pc = 0x11123d1c; continue;
 }
 0x11123d1c => {
  { let v: u32 = cpu.r32(0x350u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x358u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11123d62; continue;
 }
 0x11123d2a => {
  { let v = cpu.rf32(0x350u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11123d47; continue; }
  pc = 0x11123d3f; continue;
 }
 0x11123d3f => {
  { let v = cpu.st(0); cpu.wf32(0x358u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x11123d62; continue;
 }
 0x11123d47 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153ba0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11123d62; continue; }
  pc = 0x11123d5c; continue;
 }
 0x11123d5c => {
  { let v: u32 = cpu.esi; cpu.w32(0x358u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11123d62; continue;
 }
 0x11123d62 => {
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.rf64(0x11153388u32); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); }
  { let v = cpu.rf64(0x11153388u32); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce594u32, v); }
  if cpu.zf { pc = 0x11123e04; continue; }
  pc = 0x11123dcf; continue;
 }
 0x11123dcf => {
  { let v = cpu.rf32(0x112ce588u32); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11123e04); f_1100ba10(cpu);
  pc = 0x11123e04; continue;
 }
 0x11123e04 => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11123e63; continue; }
  pc = 0x11123e0c; continue;
 }
 0x11123e0c => {
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce588u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce58cu32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11123e63); f_1100ba10(cpu);
  pc = 0x11123e63; continue;
 }
 0x11123e63 => {
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11123ec2; continue; }
  pc = 0x11123e6b; continue;
 }
 0x11123e6b => {
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce588u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce58cu32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11123ec2); f_1100ba10(cpu);
  pc = 0x11123ec2; continue;
 }
 0x11123ec2 => {
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11123f0c); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3acu32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  pc = 0x11123f3e; continue;
 }
 0x11123f3e => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x84u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x84u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x88u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x100u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11123fc9); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x7cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x80u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x84u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xe4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11124013); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xa8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x78u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xacu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xb0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xc4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x7cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xccu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x80u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x118u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1112408a); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0xa4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xc8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xa4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xc8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xa4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xc8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x10cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111240e9); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xd0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xd4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0xd8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xb4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xd4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xb0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xd4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xb0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xf0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11124148); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xbcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0xc0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xbcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xbcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1112419e); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0x11188648u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x78u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x370u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x94u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x11196960u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0xa4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x11196960u32; cpu.push(v); }
  { let v: u32 = 0x170u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1112420c); f_11089400(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x118u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v = cpu.rf32(0x120u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1112426f; continue; }
  pc = 0x11124233; continue;
 }
 0x11124233 => {
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1112426f; continue; }
  pc = 0x1112423e; continue;
 }
 0x1112423e => {
  { let v = cpu.rf32(0x130u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x134u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x138u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1112426f; continue;
 }
 0x1112426f => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x11123f3e; continue; }
  pc = 0x11124281; continue;
 }
 0x11124281 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1112440b; continue; }
  pc = 0x1112428c; continue;
 }
 0x1112428c => {
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x11153204u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x78u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x78u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111242be); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111242e7); f_11008400(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11124318; continue; }
  pc = 0x111242f4; continue;
 }
 0x111242f4 => {
  { let v = cpu.rf32(0x11153204u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1112431a; continue;
 }
 0x11124318 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x1112431a; continue;
 }
 0x1112431a => {
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x111243c7; continue; }
  pc = 0x11124399; continue;
 }
 0x11124399 => {
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x111243c7; continue; }
  pc = 0x111243aa; continue;
 }
 0x111243aa => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x111243bf; continue; }
  pc = 0x111243b7; continue;
 }
 0x111243b7 => {
  { let v = cpu.rf32(0x11153234u32); cpu.fpush(v); }
  pc = 0x11124403; continue;
 }
 0x111243bf => {
  { let v = cpu.rf32(0x11153230u32); cpu.fpush(v); }
  pc = 0x11124403; continue;
 }
 0x111243c7 => {
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  cpu.push(0x111243e8); f_11139dc4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11124403; continue; }
  pc = 0x111243fd; continue;
 }
 0x111243fd => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  pc = 0x11124403; continue;
 }
 0x11124403 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8cu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1112440b; continue;
 }
 0x1112440b => {
  { let v = cpu.rf32(0x358u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11158184u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if cpu.zf { pc = 0x111245e6; continue; }
  pc = 0x11124429; continue;
 }
 0x11124429 => {
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11158180u32); cpu.set_st(0, v); }
  { let v: u32 = 0x68u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11158180u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x354u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf32(0xb8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11124493); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x368u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11124508; continue; }
  pc = 0x111244fc; continue;
 }
 0x111244fc => {
  { let v: u32 = cpu.r32(0x368u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11124540; continue;
 }
 0x11124508 => {
  { let v = cpu.rf32(0x368u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11124523; continue; }
  pc = 0x1112451d; continue;
 }
 0x1112451d => {
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11124540; continue;
 }
 0x11124523 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11158178u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11124540; continue; }
  pc = 0x11124538; continue;
 }
 0x11124538 => {
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11124540; continue;
 }
 0x11124540 => {
  { let v = cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11124566); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x6cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x364u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x70u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153f68u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x78u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153f68u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x78u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x7cu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153f68u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x7cu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x3ecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111245da; continue; }
  pc = 0x111245c1; continue;
 }
 0x111245c1 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x11153ce4u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x111245d6; continue; }
  pc = 0x111245ce; continue;
 }
 0x111245ce => {
  { let v: u32 = 0x43af0000u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x111245d6; continue;
 }
 0x111245d6 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x111245da; continue;
 }
 0x111245da => {
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x78u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x78u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1112460a; continue;
 }
 0x111245e6 => {
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153ebcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x78u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153ebcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x78u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x7cu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153ebcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x7cu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1112460a; continue;
 }
 0x1112460a => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x111a8214u32); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x11124651); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8cu32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x8cu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x90u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x90u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x94u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x94u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x111246bc); cpu.call(t);
  pc = 0x111246bc; continue;
 }
 0x111246bc => {
  { let v = cpu.rf32(0xb0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf32(0xb4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = 0x68u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = cpu.rf32(0xb8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3dcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if cpu.zf { pc = 0x11124a38; continue; }
  pc = 0x1112470f; continue;
 }
 0x1112470f => {
  { cpu.sub32(cpu.r32(0x33cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x11124a38; continue; }
  pc = 0x1112471b; continue;
 }
 0x1112471b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1112472c); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.rf32(0x354u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.edi; cpu.w32(0x198u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1112485f; continue; }
  pc = 0x11124753; continue;
 }
 0x11124753 => {
  { let v: u32 = 0x1118863cu32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x1112477d; continue; }
  pc = 0x1112475c; continue;
 }
 0x1112475c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11124768); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x111249f4; continue;
 }
 0x1112477d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x111247d6; continue; }
  pc = 0x11124785; continue;
 }
 0x11124785 => {
  { let v: u32 = 0x1118863cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111247a4); f_11116d20(cpu);
  { let v: u32 = 0x1118863cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x111249f4; continue;
 }
 0x111247d6 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118863cu32); }
  if cpu.zf { pc = 0x111249f4; continue; }
  pc = 0x111247e2; continue;
 }
 0x111247e2 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111247eb); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118863cu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11124836; continue; }
  pc = 0x111247f8; continue;
 }
 0x111247f8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118863cu32); }
  if cpu.cf { pc = 0x11124836; continue; }
  pc = 0x11124805; continue;
 }
 0x11124805 => {
  { let v: u8 = cpu.r8(0x1118863cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118863cu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11124928; continue; }
  pc = 0x1112481c; continue;
 }
 0x1112481c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118863cu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1112481c; continue; }
  pc = 0x11124831; continue;
 }
 0x11124831 => {
  pc = 0x11124928; continue;
 }
 0x11124836 => {
  { let v: u32 = 0x1118863cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11124855); f_11116d20(cpu);
  { let v: u32 = 0x1118863cu32; cpu.edi = v; }
  pc = 0x111249cc; continue;
 }
 0x1112485f => {
  { let v = cpu.rf32(0x354u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1112493a; continue; }
  pc = 0x11124876; continue;
 }
 0x11124876 => {
  { let v: u32 = 0x1118862cu32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x111248a0; continue; }
  pc = 0x1112487f; continue;
 }
 0x1112487f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1112488b); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x111249f4; continue;
 }
 0x111248a0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x111248d1; continue; }
  pc = 0x111248a8; continue;
 }
 0x111248a8 => {
  { let v: u32 = 0x1118862cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111248c7); f_11116d20(cpu);
  { let v: u32 = 0x1118862cu32; cpu.edi = v; }
  pc = 0x111249cc; continue;
 }
 0x111248d1 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118862cu32); }
  if cpu.zf { pc = 0x111249f4; continue; }
  pc = 0x111248dd; continue;
 }
 0x111248dd => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111248e6); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118862cu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x111248a8; continue; }
  pc = 0x111248f3; continue;
 }
 0x111248f3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x1118862cu32); }
  if cpu.cf { pc = 0x111248a8; continue; }
  pc = 0x11124900; continue;
 }
 0x11124900 => {
  { let v: u8 = cpu.r8(0x1118862cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118862cu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11124928; continue; }
  pc = 0x11124913; continue;
 }
 0x11124913 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118862cu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11124913; continue; }
  pc = 0x11124928; continue;
 }
 0x11124928 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x111249f4; continue;
 }
 0x1112493a => {
  { let v: u32 = 0x11188620u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1112487f; continue; }
  pc = 0x11124947; continue;
 }
 0x11124947 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x111249a8; continue; }
  pc = 0x1112494f; continue;
 }
 0x1112494f => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x11188620u32); }
  if cpu.zf { pc = 0x111249f4; continue; }
  pc = 0x1112495b; continue;
 }
 0x1112495b => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11124964); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x11188620u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x111249a8; continue; }
  pc = 0x11124971; continue;
 }
 0x11124971 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x11188620u32); }
  if cpu.cf { pc = 0x111249a8; continue; }
  pc = 0x1112497e; continue;
 }
 0x1112497e => {
  { let v: u8 = cpu.r8(0x11188620u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x11188620u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11124928; continue; }
  pc = 0x11124991; continue;
 }
 0x11124991 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x11188620u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11124991; continue; }
  pc = 0x111249a6; continue;
 }
 0x111249a6 => {
  pc = 0x11124928; continue;
 }
 0x111249a8 => {
  { let v: u32 = 0x11188620u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111249c7); f_11116d20(cpu);
  { let v: u32 = 0x11188620u32; cpu.edi = v; }
  pc = 0x111249cc; continue;
 }
 0x111249cc => {
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x111249f4; continue;
 }
 0x111249f4 => {
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11124a07); f_11001fa0(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0xfcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11124a17); f_11001900(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11124a1e); f_11079a60(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x198u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11124a38; continue; }
  pc = 0x11124a33; continue;
 }
 0x11124a33 => {
  cpu.push(0x11124a38); f_11006d80(cpu);
  pc = 0x11124a38; continue;
 }
 0x11124a38 => {
  { let v = cpu.rf32(0xb0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x48u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xbcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xc8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x54u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11124c84; continue; }
  pc = 0x11124ac4; continue;
 }
 0x11124ac4 => {
  { let v: u32 = cpu.r32(0x3a8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xa0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11124af3); f_11009350(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x3a4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x100u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11124b35); f_11009350(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x3a0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x128u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11124b77); f_11009350(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x13cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11124bb4); f_11008360(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xfcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11124bd6); f_11008360(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x10cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11124bf8); f_11008360(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.push(0x11124c12); cpu.call(t);
  { cpu.sub32(cpu.r32(0x3dcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x11124c84; continue; }
  pc = 0x11124c1a; continue;
 }
 0x11124c1a => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x11124c40); f_1100ba10(cpu);
  { let v: u32 = 0x8cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x11124c64); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x3f4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11124c84); f_1100ba10(cpu);
  pc = 0x11124c84; continue;
 }
 0x11124c84 => {
  { let v: u32 = cpu.r32(0x320u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11124ee7; continue; }
  pc = 0x11124c94; continue;
 }
 0x11124c94 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532ecu32); cpu.set_st(0, v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11124ca8; continue;
 }
 0x11124ca8 => {
  { let v: u32 = cpu.r32(0x320u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x32cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xa0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11124cdd); f_11009350(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x328u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x100u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11124d1f); f_11009350(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x324u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x128u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11124d61); f_11009350(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x13cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11124d9a); f_11008360(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xfcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11124dbc); f_11008360(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x10cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11124dde); f_11008360(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.push(0x11124df8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x74u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x74u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x11124e18); f_1100ba10(cpu);
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x68u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x11124e38); f_1100ba10(cpu);
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x94u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x90u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  cpu.push(0x11124e61); f_11139dc4(cpu);
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = 0x168u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x11124e79); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112cac38u32; cpu.push(v); }
  cpu.push(0x11124e84); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11124ebb; continue; }
  pc = 0x11124e8b; continue;
 }
 0x11124e8b => {
  { let v: u32 = cpu.r32(0x358u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11124e9f); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11124ebb); f_1100ba50(cpu);
  pc = 0x11124ebb; continue;
 }
 0x11124ebb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x11124ed7); cpu.call(t);
  { let v: u32 = cpu.r32(0x320u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x11124ca8; continue; }
  pc = 0x11124ee7; continue;
 }
 0x11124ee7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x84u32.wrapping_add(cpu.edx)); cpu.push(0x11124ef2); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x80u32.wrapping_add(cpu.eax)); cpu.push(0x11124efd); cpu.call(t);
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x37cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x11124f23); f_1100ba10(cpu);
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11124f7b; continue; }
  pc = 0x11124f2d; continue;
 }
 0x11124f2d => {
  { let v: u32 = 0x68u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x11124f35); f_11008400(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11124f7b; continue; }
  pc = 0x11124f42; continue;
 }
 0x11124f42 => {
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11124f7b; continue; }
  pc = 0x11124f4c; continue;
 }
 0x11124f4c => {
  { cpu.and8(cpu.r8(0x164u32.wrapping_add(cpu.ebp)), 0x8u8); }
  if !cpu.zf { pc = 0x11124f7b; continue; }
  pc = 0x11124f55; continue;
 }
 0x11124f55 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3dcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0xfffdffffu32; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0x160u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x11124f7b; continue; }
  pc = 0x11124f71; continue;
 }
 0x11124f71 => {
  { let v: u32 = 0x0u32; cpu.w32(0xa4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11124f7b; continue;
 }
 0x11124f7b => {
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11124fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11124fa0); }
 let mut pc: u32 = 0x11124fa0;
 loop { match pc {
 0x11124fa0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x34u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11124ff4; continue; }
  pc = 0x11124fcb; continue;
 }
 0x11124fcb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11124ff4; continue; }
  pc = 0x11124fd3; continue;
 }
 0x11124fd3 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x11124fe8; continue; }
  pc = 0x11124fd8; continue;
 }
 0x11124fd8 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11124fe5); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11124fe8; continue;
 }
 0x11124fe8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11124ff0); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x11125006; continue;
 }
 0x11124ff4 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11125001); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x11125006; continue;
 }
 0x11125006 => {
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.zf { pc = 0x11125197; continue; }
  pc = 0x11125014; continue;
 }
 0x11125014 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x112cd7bcu32)); }
  if cpu.zf { pc = 0x11125197; continue; }
  pc = 0x11125020; continue;
 }
 0x11125020 => {
  { let v: u32 = cpu.r32(0x3dcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11125032; continue; }
  pc = 0x1112502a; continue;
 }
 0x1112502a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11125197; continue; }
  pc = 0x11125032; continue;
 }
 0x11125032 => {
  { let v: u32 = 0x37cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153318u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11125197; continue; }
  pc = 0x111250bb; continue;
 }
 0x111250bb => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = 0x11188664u32; cpu.push(v); }
  cpu.push(0x111250da); f_11001900(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x54u32.wrapping_add(cpu.edx)); cpu.push(0x111250e1); cpu.call(t);
  { let v = cpu.rf32(0x11153204u32); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = 0x1eu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11154650u32); cpu.set_st(0, v); }
  cpu.push(0x1112512e); f_11139dc4(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x11153244u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x34cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11125197); f_11077bc0(cpu);
  pc = 0x11125197; continue;
 }
 0x11125197 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x34u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111251a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111251a0); }
 let mut pc: u32 = 0x111251a0;
 loop { match pc {
 0x111251a0 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111251b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111251b0); }
 let mut pc: u32 = 0x111251b0;
 loop { match pc {
 0x111251b0 => {
  { let v: u32 = cpu.r32(0x3dcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111251c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111251c0); }
 let mut pc: u32 = 0x111251c0;
 loop { match pc {
 0x111251c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x11125203; continue; }
  pc = 0x111251d5; continue;
 }
 0x111251d5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11125203; continue; }
  pc = 0x111251dc; continue;
 }
 0x111251dc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x111251ef; continue; }
  pc = 0x111251e0; continue;
 }
 0x111251e0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x111251ec); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x111251ef; continue;
 }
 0x111251ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111251f7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x368u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11125203 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1112520f); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x368u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125230); }
 let mut pc: u32 = 0x11125230;
 loop { match pc {
 0x11125230 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x11125273; continue; }
  pc = 0x11125245; continue;
 }
 0x11125245 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11125273; continue; }
  pc = 0x1112524c; continue;
 }
 0x1112524c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1112525f; continue; }
  pc = 0x11125250; continue;
 }
 0x11125250 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1112525c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1112525f; continue;
 }
 0x1112525f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11125267); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x350u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11125273 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1112527f); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x350u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111252a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111252a0); }
 let mut pc: u32 = 0x111252a0;
 loop { match pc {
 0x111252a0 => {
  cpu.push(0x111252a5); f_111252b0(cpu);
  pc = 0x111252e0; continue;
 }
 0x111252e0 => {
  { let v = 0x111252f0u32; cpu.push(v); }
  cpu.push(0x111252ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111252b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111252b0); }
 let mut pc: u32 = 0x111252b0;
 loop { match pc {
 0x111252b0 => {
  { let v = 0x3f4u32; cpu.push(v); }
  { let v = 0x11125310u32; cpu.push(v); }
  { let v = 0x111881f0u32; cpu.push(v); }
  { let v = 0x11188598u32; cpu.push(v); }
  { let v = 0x11188684u32; cpu.push(v); }
  { let v = 0x11188674u32; cpu.push(v); }
  { let v: u32 = 0x112cb058u32; cpu.ecx = v; }
  cpu.push(0x111252d8); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111252f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111252f0); }
 let mut pc: u32 = 0x111252f0;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111252f0 => {
  { let v: u8 = cpu.r8(0x112cac33u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1112530e; continue; }
  pc = 0x111252fc; continue;
 }
 0x111252fc => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112cac33u32, v); }
  { let v: u32 = 0x112cb058u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x1112530e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125310); }
 let mut pc: u32 = 0x11125310;
 loop { match pc {
 0x11125310 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151c4bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x3f4u32; cpu.push(v); }
  cpu.push(0x11125330); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11125359; continue; }
  pc = 0x11125343; continue;
 }
 0x11125343 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1112534a); f_11125380(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11125359 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125370); }
 let mut pc: u32 = 0x11125370;
 loop { match pc {
 0x11125370 => {
  { let v: u32 = 0x112cb058u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125380); }
 let mut pc: u32 = 0x11125380;
 loop { match pc {
 0x11125380 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11125388); f_11122350(cpu);
  { let v: u32 = 0x11158188u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x111253b0; continue; }
  pc = 0x11125397; continue;
 }
 0x11125397 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x3dcu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), 0x8u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  pc = 0x111253b0; continue;
 }
 0x111253b0 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111253c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111253c0); }
 let mut pc: u32 = 0x111253c0;
 loop { match pc {
 0x111253c0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x111253c8); f_111253e0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x111253d8; continue; }
  pc = 0x111253cf; continue;
 }
 0x111253cf => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111253d5); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x111253d8; continue;
 }
 0x111253d8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111253e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111253e0); }
 let mut pc: u32 = 0x111253e0;
 loop { match pc {
 0x111253e0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151c92u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x378u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = 0x3u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1112543e; continue; }
  pc = 0x11125413; continue;
 }
 0x11125413 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x11125438; continue; }
  pc = 0x1112541c; continue;
 }
 0x1112541c => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x11125438; continue; }
  pc = 0x11125420; continue;
 }
 0x11125420 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1112542f; continue; }
  pc = 0x11125426; continue;
 }
 0x11125426 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112542c); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1112542f; continue;
 }
 0x1112542f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11125435); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11125438; continue;
 }
 0x11125438 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x378u32.wrapping_add(cpu.edi), v); }
  pc = 0x1112543e; continue;
 }
 0x1112543e => {
  { let v: u32 = cpu.r32(0x374u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x11125470; continue; }
  pc = 0x1112544d; continue;
 }
 0x1112544d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x1112546a; continue; }
  pc = 0x11125456; continue;
 }
 0x11125456 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1112546a; continue; }
  pc = 0x1112545a; continue;
 }
 0x1112545a => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11125461); f_1100a5a0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11125467); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1112546a; continue;
 }
 0x1112546a => {
  { let v: u32 = cpu.ebx; cpu.w32(0x374u32.wrapping_add(cpu.edi), v); }
  pc = 0x11125470; continue;
 }
 0x11125470 => {
  { let v: u32 = cpu.r32(0x34cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x340u32.wrapping_add(cpu.edi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x11125491; continue; }
  pc = 0x11125486; continue;
 }
 0x11125486 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1112548e); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x11125491; continue;
 }
 0x11125491 => {
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x330u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x111254d9; continue; }
  pc = 0x111254a7; continue;
 }
 0x111254a7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x111254be; continue; }
  pc = 0x111254ae; continue;
 }
 0x111254ae => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edx)), cpu.eax); }
  if !cpu.zf { pc = 0x111254b8; continue; }
  pc = 0x111254b3; continue;
 }
 0x111254b3 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111254d6; continue;
 }
 0x111254b8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111254be; continue;
 }
 0x111254be => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x111254d6; continue;
 }
 0x111254d6 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x111254d9; continue;
 }
 0x111254d9 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111254e8); f_110f0460(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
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
pub fn f_11125500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125500); }
 let mut pc: u32 = 0x11125500;
 loop { match pc {
 0x11125500 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151d15u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x6cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x16cu32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1112552c); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi | 0x80u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x264u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11125559; continue; }
  pc = 0x11125553; continue;
 }
 0x11125553 => {
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | cpu.esi; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x11125559; continue;
 }
 0x11125559 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x11125583; continue; }
  pc = 0x11125567; continue;
 }
 0x11125567 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x11125583; continue; }
  pc = 0x1112556c; continue;
 }
 0x1112556c => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11125573); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1112557a); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  pc = 0x11125599; continue;
 }
 0x11125583 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112558f); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  pc = 0x11125599; continue;
 }
 0x11125599 => {
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1112582f; continue; }
  pc = 0x111255a7; continue;
 }
 0x111255a7 => {
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111534d0u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111255e4); f_11006e90(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x68u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x6cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x70u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x33cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11125621); f_11006e90(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11125628); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = 0x2u8; cpu.w8(0x84u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1112564b; continue; }
  pc = 0x1112563b; continue;
 }
 0x1112563b => {
  { let v = 0x11194568u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11125647); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1112564d; continue;
 }
 0x1112564b => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1112564d; continue;
 }
 0x1112564d => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = 0x1u8; cpu.w8(0x84u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x111256a3; continue; }
  pc = 0x11125660; continue;
 }
 0x11125660 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11125667); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u8 = 0x3u8; cpu.w8(0x84u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1112568d; continue; }
  pc = 0x1112567c; continue;
 }
 0x1112567c => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11125689); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x1112568f; continue;
 }
 0x1112568d => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x1112568f; continue;
 }
 0x1112568f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x111256a1); f_11028600(cpu);
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x111256a3; continue;
 }
 0x111256a3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111256ad); f_1109d4a0(cpu);
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x84u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x111256c2); f_110287d0(cpu);
  { let v: u32 = 0x64u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x84u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111256d3); f_11001840(cpu);
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x84u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111256e4); f_11065c90(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x111256ec); f_110a21f0(cpu);
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1115465cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11125768); f_11008400(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11125799; continue; }
  pc = 0x11125775; continue;
 }
 0x11125775 => {
  { let v = cpu.rf32(0x11153204u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11125799; continue;
 }
 0x11125799 => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v = 0x1eu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x32u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11125805); f_11077bc0(cpu);
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1112582a; continue; }
  pc = 0x11125820; continue;
 }
 0x11125820 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1112582a); f_11006df0(cpu);
  pc = 0x1112582a; continue;
 }
 0x1112582a => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x1112582f; continue;
 }
 0x1112582f => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x8u8); }
  if cpu.zf { pc = 0x11125879; continue; }
  pc = 0x1112583a; continue;
 }
 0x1112583a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532f8u32); cpu.set_st(0, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x11125876); f_1107ed70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x11125879; continue;
 }
 0x11125879 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x4u8); }
  if cpu.zf { pc = 0x111258ca; continue; }
  pc = 0x11125884; continue;
 }
 0x11125884 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1112588c); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) | 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.eax)), cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x111258af; continue; }
  pc = 0x111258a9; continue;
 }
 0x111258a9 => {
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | cpu.esi; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x111258af; continue;
 }
 0x111258af => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0xc3160000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111258c7); f_110c2330(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x111258ca; continue;
 }
 0x111258ca => {
  { let v: u32 = cpu.r32(0x320u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x320u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x11125930; continue; }
  pc = 0x111258da; continue;
 }
 0x111258da => {
  { let v: u32 = 0x6u32; cpu.ebp = v; }
  pc = 0x111258df; continue;
 }
 0x111258df => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x111258e8); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebp; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11125908; continue; }
  pc = 0x111258fa; continue;
 }
 0x111258fa => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11125906); f_110a01f0(cpu);
  pc = 0x1112590a; continue;
 }
 0x11125908 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1112590a; continue;
 }
 0x1112590a => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11125921); f_110a26b0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x320u32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x111258df; continue; }
  pc = 0x1112592e; continue;
 }
 0x1112592e => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11125930; continue;
 }
 0x11125930 => {
  { let v: u32 = cpu.r32(0x150u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if cpu.zf { pc = 0x111259dc; continue; }
  pc = 0x11125940; continue;
 }
 0x11125940 => {
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  pc = 0x11125947; continue;
 }
 0x11125947 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1112596b; continue; }
  pc = 0x1112594f; continue;
 }
 0x1112594f => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11125967; continue; }
  pc = 0x11125953; continue;
 }
 0x11125953 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1112596b; continue; }
  pc = 0x1112595d; continue;
 }
 0x1112595d => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11125947; continue; }
  pc = 0x11125967; continue;
 }
 0x11125967 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11125970; continue;
 }
 0x1112596b => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11125970; continue;
 }
 0x11125970 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111259da; continue; }
  pc = 0x11125974; continue;
 }
 0x11125974 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1112597c); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x111259da; continue; }
  pc = 0x11125985; continue;
 }
 0x11125985 => {
  { let v: u32 = 0x7u32; cpu.edi = v; }
  pc = 0x1112598a; continue;
 }
 0x1112598a => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11125991); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111259b1; continue; }
  pc = 0x111259a3; continue;
 }
 0x111259a3 => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x111259af); f_110a01f0(cpu);
  pc = 0x111259b3; continue;
 }
 0x111259b1 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x111259b3; continue;
 }
 0x111259b3 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111259ca); f_110a26b0(cpu);
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111259d1); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1112598a; continue; }
  pc = 0x111259da; continue;
 }
 0x111259da => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x111259dc; continue;
 }
 0x111259dc => {
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11125b5b; continue; }
  pc = 0x111259f0; continue;
 }
 0x111259f0 => {
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x111259f5; continue;
 }
 0x111259f5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x11125a19; continue; }
  pc = 0x111259fd; continue;
 }
 0x111259fd => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11125a15; continue; }
  pc = 0x11125a01; continue;
 }
 0x11125a01 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x11125a19; continue; }
  pc = 0x11125a0b; continue;
 }
 0x11125a0b => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x111259f5; continue; }
  pc = 0x11125a15; continue;
 }
 0x11125a15 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11125a1e; continue;
 }
 0x11125a19 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11125a1e; continue;
 }
 0x11125a1e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11125b59; continue; }
  pc = 0x11125a26; continue;
 }
 0x11125a26 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11125a32); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x11125b59; continue; }
  pc = 0x11125a3f; continue;
 }
 0x11125a3f => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11125a46); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x8u32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11125a6c; continue; }
  pc = 0x11125a5c; continue;
 }
 0x11125a5c => {
  { let v = 0x11193a20u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11125a68); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x11125a6e; continue;
 }
 0x11125a6c => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11125a6e; continue;
 }
 0x11125a6e => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11125ac7; continue; }
  pc = 0x11125a80; continue;
 }
 0x11125a80 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11125a87); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x9u32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11125ab0; continue; }
  pc = 0x11125a9f; continue;
 }
 0x11125a9f => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11125aac); f_11028fc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x11125ab2; continue;
 }
 0x11125ab0 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11125ab2; continue;
 }
 0x11125ab2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11125ac7); f_11028600(cpu);
  pc = 0x11125ac7; continue;
 }
 0x11125ac7 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11125ad8); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0xau32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x11125af4; continue; }
  pc = 0x11125aeb; continue;
 }
 0x11125aeb => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11125af4); f_11028600(cpu);
  pc = 0x11125af4; continue;
 }
 0x11125af4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x11125b09; continue; }
  pc = 0x11125afe; continue;
 }
 0x11125afe => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11125b09); f_11028600(cpu);
  pc = 0x11125b09; continue;
 }
 0x11125b09 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x11125b1e); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11125b39); f_11006f10(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11125b41); f_110a21f0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x11125b4c); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if !cpu.zf { pc = 0x11125a3f; continue; }
  pc = 0x11125b59; continue;
 }
 0x11125b59 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11125b5b; continue;
 }
 0x11125b5b => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11125b62); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0xbu32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11125b89; continue; }
  pc = 0x11125b7b; continue;
 }
 0x11125b7b => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11125b87); f_110a01f0(cpu);
  pc = 0x11125b8b; continue;
 }
 0x11125b89 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11125b8b; continue;
 }
 0x11125b8b => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11125ba0); f_110a26b0(cpu);
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125bc0); }
 let mut pc: u32 = 0x11125bc0;
 loop { match pc {
 0x11125bc0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0xbcu32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125bd0); }
 let mut pc: u32 = 0x11125bd0;
 loop { match pc {
 0x11125bd0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0x9cu32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125be0); }
 let mut pc: u32 = 0x11125be0;
 loop { match pc {
 0x11125be0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0xe0u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125bf0); }
 let mut pc: u32 = 0x11125bf0;
 loop { match pc {
 0x11125bf0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0xc0u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125c00); }
 let mut pc: u32 = 0x11125c00;
 loop { match pc {
 0x11125c00 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0xc4u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125c10); }
 let mut pc: u32 = 0x11125c10;
 loop { match pc {
 0x11125c10 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0xa8u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125c20); }
 let mut pc: u32 = 0x11125c20;
 loop { match pc {
 0x11125c20 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0xb0u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125c30); }
 let mut pc: u32 = 0x11125c30;
 loop { match pc {
 0x11125c30 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0x90u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125c40); }
 let mut pc: u32 = 0x11125c40;
 loop { match pc {
 0x11125c40 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0xb4u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125c50); }
 let mut pc: u32 = 0x11125c50;
 loop { match pc {
 0x11125c50 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125c60); }
 let mut pc: u32 = 0x11125c60;
 loop { match pc {
 0x11125c60 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11125c6e); f_110e3fd0(cpu);
  { let v: u32 = 0x320u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125c7c); f_1102dfc0(cpu);
  { let v: u32 = cpu.add32(cpu.esi, 0x324u32); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11125c8a); f_1102df40(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125c90); }
 let mut pc: u32 = 0x11125c90;
 loop { match pc {
 0x11125c90 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11125c9e); f_110e3fd0(cpu);
  { let v: u32 = 0x320u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125cac); f_1102dfc0(cpu);
  { let v: u32 = 0x324u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11125cba); f_1102df40(cpu);
  { let v: u32 = 0x330u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11125cc8); f_1102e130(cpu);
  { let v: u32 = 0x340u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125cd6); f_1102e130(cpu);
  { let v: u32 = 0x350u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11125ce4); f_1102dec0(cpu);
  { let v: u32 = 0x354u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11125cf2); f_1102dec0(cpu);
  { let v: u32 = 0x358u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125d00); f_1102dec0(cpu);
  { let v: u32 = 0x35cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11125d0e); f_1102dec0(cpu);
  { let v: u32 = 0x360u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11125d1c); f_1102dec0(cpu);
  { let v: u32 = 0x364u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125d2a); f_1102dec0(cpu);
  { let v: u32 = 0x368u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11125d38); f_1102dec0(cpu);
  { let v: u32 = 0x36cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11125d46); f_1102dec0(cpu);
  { let v: u32 = 0x370u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125d54); f_1102dec0(cpu);
  { let v: u32 = 0x374u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11125d62); f_1102e450(cpu);
  { let v: u32 = 0x378u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11125d70); f_1102e450(cpu);
  { let v: u32 = 0x37cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125d7e); f_1102df40(cpu);
  { let v: u32 = 0x388u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11125d8c); f_1102df40(cpu);
  { let v: u32 = 0x394u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11125d9a); f_1102df40(cpu);
  { let v: u32 = 0x3a0u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125da8); f_1102df40(cpu);
  { let v: u32 = 0x3acu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11125db6); f_1102df40(cpu);
  { let v: u32 = 0x3b8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11125dc4); f_1102df40(cpu);
  { let v: u32 = 0x3c4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125dd2); f_1102df40(cpu);
  { let v: u32 = 0x3d0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11125de0); f_1102df40(cpu);
  { let v: u32 = 0x3dcu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11125dee); f_1102dec0(cpu);
  { let v: u32 = 0x3e0u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125dfc); f_1102dec0(cpu);
  { let v: u32 = 0x3e4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11125e0a); f_1102dec0(cpu);
  { let v: u32 = 0x3e8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11125e18); f_1102dec0(cpu);
  { let v: u32 = 0x3ecu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11125e26); f_1102dec0(cpu);
  { let v: u32 = cpu.add32(cpu.esi, 0x3f0u32); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11125e34); f_1102dec0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125e40); }
 let mut pc: u32 = 0x11125e40;
 loop { match pc {
 0x11125e40 => {
  cpu.push(0x11125e45); f_11125e50(cpu);
  pc = 0x11125e70; continue;
 }
 0x11125e70 => {
  { let v = 0x11125e80u32; cpu.push(v); }
  cpu.push(0x11125e7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125e50); }
 let mut pc: u32 = 0x11125e50;
 loop { match pc {
 0x11125e50 => {
  { let v = 0x11188830u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11188820u32; cpu.push(v); }
  { let v: u32 = 0x112cba40u32; cpu.ecx = v; }
  cpu.push(0x11125e6a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125e80); }
 let mut pc: u32 = 0x11125e80;
 loop { match pc {
 0x11125e80 => {
  { let v: u32 = 0x112cba40u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125e90); }
 let mut pc: u32 = 0x11125e90;
 loop { match pc {
 0x11125e90 => {
  cpu.push(0x11125e95); f_11125ea0(cpu);
  pc = 0x11125ec0; continue;
 }
 0x11125ec0 => {
  { let v = 0x11125ed0u32; cpu.push(v); }
  cpu.push(0x11125eca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125ea0); }
 let mut pc: u32 = 0x11125ea0;
 loop { match pc {
 0x11125ea0 => {
  { let v = 0x1118886cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188860u32; cpu.push(v); }
  { let v: u32 = 0x112cb398u32; cpu.ecx = v; }
  cpu.push(0x11125eba); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125ed0); }
 let mut pc: u32 = 0x11125ed0;
 loop { match pc {
 0x11125ed0 => {
  { let v: u32 = 0x112cb398u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125ee0); }
 let mut pc: u32 = 0x11125ee0;
 loop { match pc {
 0x11125ee0 => {
  cpu.push(0x11125ee5); f_11125ef0(cpu);
  pc = 0x11125f20; continue;
 }
 0x11125f20 => {
  { let v = 0x11125f30u32; cpu.push(v); }
  cpu.push(0x11125f2a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125ef0); }
 let mut pc: u32 = 0x11125ef0;
 loop { match pc {
 0x11125ef0 => {
  { let v = 0x11188920u32; cpu.push(v); }
  { let v = 0x11188910u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188904u32; cpu.push(v); }
  { let v: u32 = 0x112cb3e8u32; cpu.ecx = v; }
  cpu.push(0x11125f10); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125f30); }
 let mut pc: u32 = 0x11125f30;
 loop { match pc {
 0x11125f30 => {
  { let v: u32 = 0x112cb3e8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125f40); }
 let mut pc: u32 = 0x11125f40;
 loop { match pc {
 0x11125f40 => {
  cpu.push(0x11125f45); f_11125f50(cpu);
  pc = 0x11125f70; continue;
 }
 0x11125f70 => {
  { let v = 0x11125f80u32; cpu.push(v); }
  cpu.push(0x11125f7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125f50); }
 let mut pc: u32 = 0x11125f50;
 loop { match pc {
 0x11125f50 => {
  { let v = 0x11188954u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188948u32; cpu.push(v); }
  { let v: u32 = 0x112cb6b8u32; cpu.ecx = v; }
  cpu.push(0x11125f6a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125f80); }
 let mut pc: u32 = 0x11125f80;
 loop { match pc {
 0x11125f80 => {
  { let v: u32 = 0x112cb6b8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125f90); }
 let mut pc: u32 = 0x11125f90;
 loop { match pc {
 0x11125f90 => {
  cpu.push(0x11125f95); f_11125fa0(cpu);
  pc = 0x11125fc0; continue;
 }
 0x11125fc0 => {
  { let v = 0x11125fd0u32; cpu.push(v); }
  cpu.push(0x11125fca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125fa0); }
 let mut pc: u32 = 0x11125fa0;
 loop { match pc {
 0x11125fa0 => {
  { let v = 0x111889a0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188994u32; cpu.push(v); }
  { let v: u32 = 0x112cb900u32; cpu.ecx = v; }
  cpu.push(0x11125fba); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125fd0); }
 let mut pc: u32 = 0x11125fd0;
 loop { match pc {
 0x11125fd0 => {
  { let v: u32 = 0x112cb900u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125fe0); }
 let mut pc: u32 = 0x11125fe0;
 loop { match pc {
 0x11125fe0 => {
  cpu.push(0x11125fe5); f_11125ff0(cpu);
  pc = 0x11126010; continue;
 }
 0x11126010 => {
  { let v = 0x11126020u32; cpu.push(v); }
  cpu.push(0x1112601a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11125ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11125ff0); }
 let mut pc: u32 = 0x11125ff0;
 loop { match pc {
 0x11125ff0 => {
  { let v = 0x111889f4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x111889e4u32; cpu.push(v); }
  { let v: u32 = 0x112cb578u32; cpu.ecx = v; }
  cpu.push(0x1112600a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126020); }
 let mut pc: u32 = 0x11126020;
 loop { match pc {
 0x11126020 => {
  { let v: u32 = 0x112cb578u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126030); }
 let mut pc: u32 = 0x11126030;
 loop { match pc {
 0x11126030 => {
  cpu.push(0x11126035); f_11126040(cpu);
  pc = 0x11126060; continue;
 }
 0x11126060 => {
  { let v = 0x11126070u32; cpu.push(v); }
  cpu.push(0x1112606a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126040); }
 let mut pc: u32 = 0x11126040;
 loop { match pc {
 0x11126040 => {
  { let v = 0x11188a3cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188a2cu32; cpu.push(v); }
  { let v: u32 = 0x112cb248u32; cpu.ecx = v; }
  cpu.push(0x1112605a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126070); }
 let mut pc: u32 = 0x11126070;
 loop { match pc {
 0x11126070 => {
  { let v: u32 = 0x112cb248u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126080); }
 let mut pc: u32 = 0x11126080;
 loop { match pc {
 0x11126080 => {
  cpu.push(0x11126085); f_11126090(cpu);
  pc = 0x111260b0; continue;
 }
 0x111260b0 => {
  { let v = 0x111260c0u32; cpu.push(v); }
  cpu.push(0x111260ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126090); }
 let mut pc: u32 = 0x11126090;
 loop { match pc {
 0x11126090 => {
  { let v = 0x11188a84u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188a78u32; cpu.push(v); }
  { let v: u32 = 0x112cb668u32; cpu.ecx = v; }
  cpu.push(0x111260aa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111260c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111260c0); }
 let mut pc: u32 = 0x111260c0;
 loop { match pc {
 0x111260c0 => {
  { let v: u32 = 0x112cb668u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111260d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111260d0); }
 let mut pc: u32 = 0x111260d0;
 loop { match pc {
 0x111260d0 => {
  cpu.push(0x111260d5); f_111260e0(cpu);
  pc = 0x11126100; continue;
 }
 0x11126100 => {
  { let v = 0x11126110u32; cpu.push(v); }
  cpu.push(0x1112610a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111260e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111260e0); }
 let mut pc: u32 = 0x111260e0;
 loop { match pc {
 0x111260e0 => {
  { let v = 0x11188ac0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188ab0u32; cpu.push(v); }
  { let v: u32 = 0x112cb860u32; cpu.ecx = v; }
  cpu.push(0x111260fa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126110); }
 let mut pc: u32 = 0x11126110;
 loop { match pc {
 0x11126110 => {
  { let v: u32 = 0x112cb860u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126120); }
 let mut pc: u32 = 0x11126120;
 loop { match pc {
 0x11126120 => {
  cpu.push(0x11126125); f_11126130(cpu);
  pc = 0x11126160; continue;
 }
 0x11126160 => {
  { let v = 0x11126170u32; cpu.push(v); }
  cpu.push(0x1112616a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126130); }
 let mut pc: u32 = 0x11126130;
 loop { match pc {
 0x11126130 => {
  { let v = 0x11188af8u32; cpu.push(v); }
  { let v = 0x11175350u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188aecu32; cpu.push(v); }
  { let v: u32 = 0x112cb950u32; cpu.ecx = v; }
  cpu.push(0x11126150); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126170); }
 let mut pc: u32 = 0x11126170;
 loop { match pc {
 0x11126170 => {
  { let v: u32 = 0x112cb950u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126180); }
 let mut pc: u32 = 0x11126180;
 loop { match pc {
 0x11126180 => {
  cpu.push(0x11126185); f_11126190(cpu);
  pc = 0x111261c0; continue;
 }
 0x111261c0 => {
  { let v = 0x111261d0u32; cpu.push(v); }
  cpu.push(0x111261ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126190); }
 let mut pc: u32 = 0x11126190;
 loop { match pc {
 0x11126190 => {
  { let v = 0x11188b28u32; cpu.push(v); }
  { let v = 0x1116e1b4u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188b20u32; cpu.push(v); }
  { let v: u32 = 0x112cb9a0u32; cpu.ecx = v; }
  cpu.push(0x111261b0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111261d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111261d0); }
 let mut pc: u32 = 0x111261d0;
 loop { match pc {
 0x111261d0 => {
  { let v: u32 = 0x112cb9a0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111261e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111261e0); }
 let mut pc: u32 = 0x111261e0;
 loop { match pc {
 0x111261e0 => {
  cpu.push(0x111261e5); f_111261f0(cpu);
  pc = 0x11126220; continue;
 }
 0x11126220 => {
  { let v = 0x11126230u32; cpu.push(v); }
  cpu.push(0x1112622a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111261f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111261f0); }
 let mut pc: u32 = 0x111261f0;
 loop { match pc {
 0x111261f0 => {
  { let v = 0x11188b64u32; cpu.push(v); }
  { let v = 0x11188b5cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188b50u32; cpu.push(v); }
  { let v: u32 = 0x112cb708u32; cpu.ecx = v; }
  cpu.push(0x11126210); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126230); }
 let mut pc: u32 = 0x11126230;
 loop { match pc {
 0x11126230 => {
  { let v: u32 = 0x112cb708u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126240); }
 let mut pc: u32 = 0x11126240;
 loop { match pc {
 0x11126240 => {
  cpu.push(0x11126245); f_11126250(cpu);
  pc = 0x11126280; continue;
 }
 0x11126280 => {
  { let v = 0x11126290u32; cpu.push(v); }
  cpu.push(0x1112628a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126250); }
 let mut pc: u32 = 0x11126250;
 loop { match pc {
 0x11126250 => {
  { let v = 0x11188b98u32; cpu.push(v); }
  { let v = 0x1117f488u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188b8cu32; cpu.push(v); }
  { let v: u32 = 0x112cb528u32; cpu.ecx = v; }
  cpu.push(0x11126270); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126290); }
 let mut pc: u32 = 0x11126290;
 loop { match pc {
 0x11126290 => {
  { let v: u32 = 0x112cb528u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111262a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111262a0); }
 let mut pc: u32 = 0x111262a0;
 loop { match pc {
 0x111262a0 => {
  cpu.push(0x111262a5); f_111262b0(cpu);
  pc = 0x111262e0; continue;
 }
 0x111262e0 => {
  { let v = 0x111262f0u32; cpu.push(v); }
  cpu.push(0x111262ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111262b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111262b0); }
 let mut pc: u32 = 0x111262b0;
 loop { match pc {
 0x111262b0 => {
  { let v = 0x11188bf8u32; cpu.push(v); }
  { let v = 0x11188be8u32; cpu.push(v); }
  { let v = 0x11188bccu32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188bc0u32; cpu.push(v); }
  { let v: u32 = 0x112cb7c0u32; cpu.ecx = v; }
  cpu.push(0x111262d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111262f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111262f0); }
 let mut pc: u32 = 0x111262f0;
 loop { match pc {
 0x111262f0 => {
  { let v: u32 = 0x112cb7c0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126300); }
 let mut pc: u32 = 0x11126300;
 loop { match pc {
 0x11126300 => {
  cpu.push(0x11126305); f_11126310(cpu);
  pc = 0x11126340; continue;
 }
 0x11126340 => {
  { let v = 0x11126350u32; cpu.push(v); }
  cpu.push(0x1112634a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126310); }
 let mut pc: u32 = 0x11126310;
 loop { match pc {
 0x11126310 => {
  { let v = 0x11188c2cu32; cpu.push(v); }
  { let v = 0x1116ecc0u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188c20u32; cpu.push(v); }
  { let v: u32 = 0x112cb758u32; cpu.ecx = v; }
  cpu.push(0x11126330); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126350); }
 let mut pc: u32 = 0x11126350;
 loop { match pc {
 0x11126350 => {
  { let v: u32 = 0x112cb758u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126360); }
 let mut pc: u32 = 0x11126360;
 loop { match pc {
 0x11126360 => {
  cpu.push(0x11126365); f_11126370(cpu);
  pc = 0x11126390; continue;
 }
 0x11126390 => {
  { let v = 0x111263a0u32; cpu.push(v); }
  cpu.push(0x1112639a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126370); }
 let mut pc: u32 = 0x11126370;
 loop { match pc {
 0x11126370 => {
  { let v = 0x11188c68u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188c58u32; cpu.push(v); }
  { let v: u32 = 0x112cb488u32; cpu.ecx = v; }
  cpu.push(0x1112638a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111263a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111263a0); }
 let mut pc: u32 = 0x111263a0;
 loop { match pc {
 0x111263a0 => {
  { let v: u32 = 0x112cb488u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111263b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111263b0); }
 let mut pc: u32 = 0x111263b0;
 loop { match pc {
 0x111263b0 => {
  cpu.push(0x111263b5); f_111263c0(cpu);
  pc = 0x111263e0; continue;
 }
 0x111263e0 => {
  { let v = 0x111263f0u32; cpu.push(v); }
  cpu.push(0x111263ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111263c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111263c0); }
 let mut pc: u32 = 0x111263c0;
 loop { match pc {
 0x111263c0 => {
  { let v = 0x11188cacu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188c9cu32; cpu.push(v); }
  { let v: u32 = 0x112cb1a8u32; cpu.ecx = v; }
  cpu.push(0x111263da); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111263f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111263f0); }
 let mut pc: u32 = 0x111263f0;
 loop { match pc {
 0x111263f0 => {
  { let v: u32 = 0x112cb1a8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126400); }
 let mut pc: u32 = 0x11126400;
 loop { match pc {
 0x11126400 => {
  cpu.push(0x11126405); f_11126410(cpu);
  pc = 0x11126440; continue;
 }
 0x11126440 => {
  { let v = 0x11126450u32; cpu.push(v); }
  cpu.push(0x1112644a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126410); }
 let mut pc: u32 = 0x11126410;
 loop { match pc {
 0x11126410 => {
  { let v = 0x11188d00u32; cpu.push(v); }
  { let v = 0x11188cf0u32; cpu.push(v); }
  { let v = 0x1116d5c4u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188ce4u32; cpu.push(v); }
  { let v: u32 = 0x112cb348u32; cpu.ecx = v; }
  cpu.push(0x11126430); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126450); }
 let mut pc: u32 = 0x11126450;
 loop { match pc {
 0x11126450 => {
  { let v: u32 = 0x112cb348u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126460); }
 let mut pc: u32 = 0x11126460;
 loop { match pc {
 0x11126460 => {
  cpu.push(0x11126465); f_11126470(cpu);
  pc = 0x11126490; continue;
 }
 0x11126490 => {
  { let v = 0x111264a0u32; cpu.push(v); }
  cpu.push(0x1112649a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126470); }
 let mut pc: u32 = 0x11126470;
 loop { match pc {
 0x11126470 => {
  { let v = 0x11188d38u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188d2cu32; cpu.push(v); }
  { let v: u32 = 0x112cb8b0u32; cpu.ecx = v; }
  cpu.push(0x1112648a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111264a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111264a0); }
 let mut pc: u32 = 0x111264a0;
 loop { match pc {
 0x111264a0 => {
  { let v: u32 = 0x112cb8b0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111264b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111264b0); }
 let mut pc: u32 = 0x111264b0;
 loop { match pc {
 0x111264b0 => {
  cpu.push(0x111264b5); f_111264c0(cpu);
  pc = 0x111264e0; continue;
 }
 0x111264e0 => {
  { let v = 0x111264f0u32; cpu.push(v); }
  cpu.push(0x111264ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111264c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111264c0); }
 let mut pc: u32 = 0x111264c0;
 loop { match pc {
 0x111264c0 => {
  { let v = 0x11188d78u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188d68u32; cpu.push(v); }
  { let v: u32 = 0x112cb9f0u32; cpu.ecx = v; }
  cpu.push(0x111264da); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111264f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111264f0); }
 let mut pc: u32 = 0x111264f0;
 loop { match pc {
 0x111264f0 => {
  { let v: u32 = 0x112cb9f0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126500); }
 let mut pc: u32 = 0x11126500;
 loop { match pc {
 0x11126500 => {
  cpu.push(0x11126505); f_11126510(cpu);
  pc = 0x11126530; continue;
 }
 0x11126530 => {
  { let v = 0x11126540u32; cpu.push(v); }
  cpu.push(0x1112653a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126510); }
 let mut pc: u32 = 0x11126510;
 loop { match pc {
 0x11126510 => {
  { let v = 0x11188dbcu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188db0u32; cpu.push(v); }
  { let v: u32 = 0x112cb5c8u32; cpu.ecx = v; }
  cpu.push(0x1112652a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126540); }
 let mut pc: u32 = 0x11126540;
 loop { match pc {
 0x11126540 => {
  { let v: u32 = 0x112cb5c8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126550); }
 let mut pc: u32 = 0x11126550;
 loop { match pc {
 0x11126550 => {
  cpu.push(0x11126555); f_11126560(cpu);
  pc = 0x11126590; continue;
 }
 0x11126590 => {
  { let v = 0x111265a0u32; cpu.push(v); }
  cpu.push(0x1112659a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126560); }
 let mut pc: u32 = 0x11126560;
 loop { match pc {
 0x11126560 => {
  { let v = 0x11188df0u32; cpu.push(v); }
  { let v = 0x11188de8u32; cpu.push(v); }
  { let v = 0x11184a30u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188ddcu32; cpu.push(v); }
  { let v: u32 = 0x112cb618u32; cpu.ecx = v; }
  cpu.push(0x11126580); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111265a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111265a0); }
 let mut pc: u32 = 0x111265a0;
 loop { match pc {
 0x111265a0 => {
  { let v: u32 = 0x112cb618u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111265b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111265b0); }
 let mut pc: u32 = 0x111265b0;
 loop { match pc {
 0x111265b0 => {
  cpu.push(0x111265b5); f_111265c0(cpu);
  pc = 0x111265e0; continue;
 }
 0x111265e0 => {
  { let v = 0x111265f0u32; cpu.push(v); }
  cpu.push(0x111265ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111265c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111265c0); }
 let mut pc: u32 = 0x111265c0;
 loop { match pc {
 0x111265c0 => {
  { let v = 0x11188e28u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188e18u32; cpu.push(v); }
  { let v: u32 = 0x112cb810u32; cpu.ecx = v; }
  cpu.push(0x111265da); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111265f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111265f0); }
 let mut pc: u32 = 0x111265f0;
 loop { match pc {
 0x111265f0 => {
  { let v: u32 = 0x112cb810u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126600); }
 let mut pc: u32 = 0x11126600;
 loop { match pc {
 0x11126600 => {
  cpu.push(0x11126605); f_11126610(cpu);
  pc = 0x11126630; continue;
 }
 0x11126630 => {
  { let v = 0x11126640u32; cpu.push(v); }
  cpu.push(0x1112663a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126610); }
 let mut pc: u32 = 0x11126610;
 loop { match pc {
 0x11126610 => {
  { let v = 0x11188e50u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11188e40u32; cpu.push(v); }
  { let v: u32 = 0x112cb4d8u32; cpu.ecx = v; }
  cpu.push(0x1112662a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126640); }
 let mut pc: u32 = 0x11126640;
 loop { match pc {
 0x11126640 => {
  { let v: u32 = 0x112cb4d8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126650); }
 let mut pc: u32 = 0x11126650;
 loop { match pc {
 0x11126650 => {
  cpu.push(0x11126655); f_11126660(cpu);
  pc = 0x11126680; continue;
 }
 0x11126680 => {
  { let v = 0x11126690u32; cpu.push(v); }
  cpu.push(0x1112668a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126660); }
 let mut pc: u32 = 0x11126660;
 loop { match pc {
 0x11126660 => {
  { let v = 0x11188ea4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11188e90u32; cpu.push(v); }
  { let v: u32 = 0x112cb1f8u32; cpu.ecx = v; }
  cpu.push(0x1112667a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126690); }
 let mut pc: u32 = 0x11126690;
 loop { match pc {
 0x11126690 => {
  { let v: u32 = 0x112cb1f8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111266a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111266a0); }
 let mut pc: u32 = 0x111266a0;
 loop { match pc {
 0x111266a0 => {
  cpu.push(0x111266a5); f_111266b0(cpu);
  pc = 0x111266d0; continue;
 }
 0x111266d0 => {
  { let v = 0x111266e0u32; cpu.push(v); }
  cpu.push(0x111266da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111266b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111266b0); }
 let mut pc: u32 = 0x111266b0;
 loop { match pc {
 0x111266b0 => {
  { let v = 0x11188f08u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11188ef0u32; cpu.push(v); }
  { let v: u32 = 0x112cb438u32; cpu.ecx = v; }
  cpu.push(0x111266ca); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111266e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111266e0); }
 let mut pc: u32 = 0x111266e0;
 loop { match pc {
 0x111266e0 => {
  { let v: u32 = 0x112cb438u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111266f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111266f0); }
 let mut pc: u32 = 0x111266f0;
 loop { match pc {
 0x111266f0 => {
  cpu.push(0x111266f5); f_11126700(cpu);
  pc = 0x11126730; continue;
 }
 0x11126730 => {
  { let v = 0x11126740u32; cpu.push(v); }
  cpu.push(0x1112673a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126700); }
 let mut pc: u32 = 0x11126700;
 loop { match pc {
 0x11126700 => {
  { let v = 0x11188f40u32; cpu.push(v); }
  { let v = 0x11188f38u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11188f2cu32; cpu.push(v); }
  { let v: u32 = 0x112cb298u32; cpu.ecx = v; }
  cpu.push(0x11126720); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126740); }
 let mut pc: u32 = 0x11126740;
 loop { match pc {
 0x11126740 => {
  { let v: u32 = 0x112cb298u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126750); }
 let mut pc: u32 = 0x11126750;
 loop { match pc {
 0x11126750 => {
  cpu.push(0x11126755); f_11126760(cpu);
  pc = 0x11126790; continue;
 }
 0x11126790 => {
  { let v = 0x111267a0u32; cpu.push(v); }
  cpu.push(0x1112679a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126760); }
 let mut pc: u32 = 0x11126760;
 loop { match pc {
 0x11126760 => {
  { let v = 0x18u32; cpu.push(v); }
  { let v = 0x111267c0u32; cpu.push(v); }
  { let v = 0x111886a0u32; cpu.push(v); }
  { let v = 0x1116f1e4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11188f80u32; cpu.push(v); }
  { let v: u32 = 0x112cb2e8u32; cpu.ecx = v; }
  cpu.push(0x11126782); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111267a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111267a0); }
 let mut pc: u32 = 0x111267a0;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111267a0 => {
  { let v: u8 = cpu.r8(0x112cb1a0u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x111267be; continue; }
  pc = 0x111267ac; continue;
 }
 0x111267ac => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112cb1a0u32, v); }
  { let v: u32 = 0x112cb2e8u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x111267be => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111267c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111267c0); }
 let mut pc: u32 = 0x111267c0;
 loop { match pc {
 0x111267c0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151d2bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x18u32; cpu.push(v); }
  cpu.push(0x111267dd); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11126806; continue; }
  pc = 0x111267f0; continue;
 }
 0x111267f0 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x111267f7); f_11126870(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11126806 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126820); }
 let mut pc: u32 = 0x11126820;
 loop { match pc {
 0x11126820 => {
  { let v: u32 = 0x112cb2e8u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126830); }
 let mut pc: u32 = 0x11126830;
 loop { match pc {
 0x11126830 => {
  cpu.push(0x11126835); f_11126840(cpu);
  pc = 0x11126850; continue;
 }
 0x11126850 => {
  { let v = 0x11126860u32; cpu.push(v); }
  cpu.push(0x1112685a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126840); }
 let mut pc: u32 = 0x11126840;
 loop { match pc {
 0x11126840 => {
  { let v: u32 = 0x112cb7a8u32; cpu.ecx = v; }
  f_11126870(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126860); }
 let mut pc: u32 = 0x11126860;
 loop { match pc {
 0x11126860 => {
  { let v: u32 = 0x112cb7a8u32; cpu.ecx = v; }
  f_11049b90(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126870); }
 let mut pc: u32 = 0x11126870;
 loop { match pc {
 0x11126870 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151d50u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1112688e); f_11065c60(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x111531ecu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1115826cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x111268e1; continue; }
  pc = 0x111268af; continue;
 }
 0x111268af => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x111268c6; continue; }
  pc = 0x111268b6; continue;
 }
 0x111268b6 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edx)), cpu.eax); }
  if !cpu.zf { pc = 0x111268c0; continue; }
  pc = 0x111268bb; continue;
 }
 0x111268bb => {
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111268de; continue;
 }
 0x111268c0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111268c6; continue;
 }
 0x111268c6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x111268de; continue;
 }
 0x111268de => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x111268e1; continue;
 }
 0x111268e1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126900); }
 let mut pc: u32 = 0x11126900;
 loop { match pc {
 0x11126900 => {
  { let v = 0x11188860u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x1112690b); cpu.call(t);
  { let v = 0x11188904u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x11126916); cpu.call(t);
  { let v = 0x11188948u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x11126921); cpu.call(t);
  { let v = 0x11188994u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x1112692c); cpu.call(t);
  { let v = 0x111889e4u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x11126937); cpu.call(t);
  { let v = 0x11188a2cu32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x11126942); cpu.call(t);
  { let v = 0x11188a78u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x1112694d); cpu.call(t);
  { let v = 0x11188ab0u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x11126958); cpu.call(t);
  { let v = 0x11188aecu32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x11126963); cpu.call(t);
  { let v = 0x11188b20u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x1112696e); cpu.call(t);
  { let v = 0x11188b50u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x11126979); cpu.call(t);
  { let v = 0x11188b8cu32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x11126984); cpu.call(t);
  { let v = 0x11188bc0u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x1112698f); cpu.call(t);
  { let v = 0x11188c20u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x1112699a); cpu.call(t);
  { let v = 0x11188c58u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x111269a5); cpu.call(t);
  { let v = 0x11188c9cu32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x111269b0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x11188ce4u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x111269be); cpu.call(t);
  { let v = 0x11188d2cu32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x111269c9); cpu.call(t);
  { let v = 0x11188d68u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x111269d4); cpu.call(t);
  { let v = 0x11188db0u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x111269df); cpu.call(t);
  { let v = 0x11188ddcu32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x111269ea); cpu.call(t);
  { let v = 0x11188e18u32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x111269f5); cpu.call(t);
  { let v = 0x11188f2cu32; cpu.push(v); }
  let t = cpu.r32(0x11196a08u32); cpu.push(0x11126a00); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126a10); }
 let mut pc: u32 = 0x11126a10;
 loop { match pc {
 0x11126a10 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v = 0x11188fc8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11126a21); f_11089f30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11126a9c; continue; }
  pc = 0x11126a28; continue;
 }
 0x11126a28 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x11126a77; continue; }
  pc = 0x11126a33; continue;
 }
 0x11126a33 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11126a6e; continue; }
  pc = 0x11126a37; continue;
 }
 0x11126a37 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if !cpu.zf { pc = 0x11126a56; continue; }
  pc = 0x11126a3e; continue;
 }
 0x11126a3e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if !cpu.zf { pc = 0x11126a50; continue; }
  pc = 0x11126a47; continue;
 }
 0x11126a47 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x11126a6e; continue;
 }
 0x11126a50 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x11126a56; continue;
 }
 0x11126a56 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11126a6e; continue;
 }
 0x11126a6e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x11126a77); f_1100c940(cpu);
  pc = 0x11126a77; continue;
 }
 0x11126a77 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11188fa8u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11126a8b); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11126a97); f_111278a0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11126a9c => {
  { let v = 0x11188f8cu32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11126aa7); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126ab0); }
 let mut pc: u32 = 0x11126ab0;
 loop { match pc {
 0x11126ab0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151d68u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11126ad0; continue;
 }
 0x11126ad0 => {
  { let v = 0x11188fc8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  cpu.push(0x11126add); f_11089f30(cpu);
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x111531ecu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11126b0f; continue; }
  pc = 0x11126b06; continue;
 }
 0x11126b06 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x11126b0f); f_1100c940(cpu);
  pc = 0x11126b0f; continue;
 }
 0x11126b0f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11126b1d); f_11070e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x11126ad0; continue; }
  pc = 0x11126b24; continue;
 }
 0x11126b24 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x11126b8f; continue; }
  pc = 0x11126b28; continue;
 }
 0x11126b28 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x11126b6e; continue; }
  pc = 0x11126b32; continue;
 }
 0x11126b32 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11126b3e; continue; }
  pc = 0x11126b36; continue;
 }
 0x11126b36 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11126b3e); f_11006df0(cpu);
  pc = 0x11126b3e; continue;
 }
 0x11126b3e => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x11126b53; continue; }
  pc = 0x11126b48; continue;
 }
 0x11126b48 => {
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x11126b6e; continue;
 }
 0x11126b53 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11126b6e; continue;
 }
 0x11126b6e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11188fa8u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11126b82); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11126b8d); f_111278a0(cpu);
  pc = 0x11126b9d; continue;
 }
 0x11126b8f => {
  { let v = 0x11188f8cu32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11126b9a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11126b9d; continue;
 }
 0x11126b9d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126bc0); }
 let mut pc: u32 = 0x11126bc0;
 loop { match pc {
 0x11126bc0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x11188fc8u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11126bd0); f_11089f30(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11126bfd; continue; }
  pc = 0x11126bd9; continue;
 }
 0x11126bd9 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11126be9); f_11012640(cpu);
  { let v = 0x11188fc8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11126bf4); f_11089f30(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11126bd9; continue; }
  pc = 0x11126bfd; continue;
 }
 0x11126bfd => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11126c4b; continue; }
  pc = 0x11126c07; continue;
 }
 0x11126c07 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x11126c2c; continue; }
  pc = 0x11126c0e; continue;
 }
 0x11126c0e => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edx)), cpu.eax); }
  if !cpu.zf { pc = 0x11126c26; continue; }
  pc = 0x11126c13; continue;
 }
 0x11126c13 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11126c26 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11126c2c; continue;
 }
 0x11126c2c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11126c4b; continue;
 }
 0x11126c4b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11126c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11126c50); }
 let mut pc: u32 = 0x11126c50;
 loop { match pc {
 0x11126c50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151d96u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x54u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11126cda; continue; }
  pc = 0x11126cc3; continue;
 }
 0x11126cc3 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11126cda; continue; }
  pc = 0x11126cc9; continue;
 }
 0x11126cc9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11126cd1); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11126cd8); f_1109d800(cpu);
  pc = 0x11126cef; continue;
 }
 0x11126cda => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11126ce7); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x11126cef; continue;
 }
 0x11126cef => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111270b9; continue; }
  pc = 0x11126cfb; continue;
 }
 0x11126cfb => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x111270b9; continue; }
  pc = 0x11126d04; continue;
 }
 0x11126d04 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x111270c7; continue; }
  pc = 0x11126d17; continue;
 }
 0x11126d17 => {
  { let v = 0x204u32; cpu.push(v); }
  cpu.push(0x11126d21); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11126d39; continue; }
  pc = 0x11126d30; continue;
 }
 0x11126d30 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11126d37); f_111275c0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x11126d39; continue;
 }
 0x11126d39 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11126d4e); f_11006e90(cpu);
  { let v = cpu.rf32(0x90u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8cu32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x94u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce594u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x11126de5; continue; }
  pc = 0x11126db0; continue;
 }
 0x11126db0 => {
  { let v = cpu.rf32(0x112ce588u32); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11126de5); f_1100ba10(cpu);
  pc = 0x11126de5; continue;
 }
 0x11126de5 => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11126e44; continue; }
  pc = 0x11126ded; continue;
 }
 0x11126ded => {
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce588u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce58cu32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11126e44); f_1100ba10(cpu);
  pc = 0x11126e44; continue;
 }
 0x11126e44 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x80u32); cpu.ebx = v; }
  { let v: u32 = 0x1d8u32.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153ea8u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153ea8u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153ea8u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11126ea1); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153ea8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153ea8u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153ea8u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11126f04); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v = cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x11126f52); cpu.call(t);
  { let v = 0x43800000u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11126f5e); f_11077770(cpu);
  { let v: u32 = 0x80u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11126fe3); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11127013); f_11009af0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.push(0x1112702d); cpu.call(t);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11127034); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x1u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11127057; continue; }
  pc = 0x11127047; continue;
 }
 0x11127047 => {
  { let v = 0x112cb3e8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11127053); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11127059; continue;
 }
 0x11127057 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11127059; continue;
 }
 0x11127059 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1112706d); f_11018820(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11127075); f_110a21f0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196aa4u32); cpu.push(0x11127085); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x111270c7; continue; }
  pc = 0x1112708c; continue;
 }
 0x1112708c => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11188fd4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112709c); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x111270ac; continue; }
  pc = 0x111270a3; continue;
 }
 0x111270a3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x111270ac); cpu.call(t);
  pc = 0x111270ac; continue;
 }
 0x111270ac => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x111270b7); f_11006e90(cpu);
  pc = 0x111270c7; continue;
 }
 0x111270b9 => {
  { let v = 0x1117f2b0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111270c4); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x111270c7; continue;
 }
 0x111270c7 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x60u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111270e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111270e0); }
 let mut pc: u32 = 0x111270e0;
 loop { match pc {
 0x111270e0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151deeu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xb0u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1112713a; continue; }
  pc = 0x1112710f; continue;
 }
 0x1112710f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1112713a; continue; }
  pc = 0x1112711b; continue;
 }
 0x1112711b => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1112712e; continue; }
  pc = 0x1112711f; continue;
 }
 0x1112711f => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1112712b); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1112712e; continue;
 }
 0x1112712e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11127136); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1112714f; continue;
 }
 0x1112713a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11127147); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.ebx = v; }
  pc = 0x1112714f; continue;
 }
 0x1112714f => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11127422; continue; }
  pc = 0x11127157; continue;
 }
 0x11127157 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x11127422; continue; }
  pc = 0x11127160; continue;
 }
 0x11127160 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x111271bd; continue; }
  pc = 0x1112716b; continue;
 }
 0x1112716b => {
  { let v = 0x11188fc8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11127176); f_11089f30(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x111271a0; continue; }
  pc = 0x11127185; continue;
 }
 0x11127185 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11127191; continue; }
  pc = 0x11127189; continue;
 }
 0x11127189 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11127191); f_11006df0(cpu);
  pc = 0x11127191; continue;
 }
 0x11127191 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x111271a0; continue; }
  pc = 0x11127198; continue;
 }
 0x11127198 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x111271a0); f_1100c940(cpu);
  pc = 0x111271a0; continue;
 }
 0x111271a0 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x111271bd; continue; }
  pc = 0x111271ab; continue;
 }
 0x111271ab => {
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x11189008u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x11127428; continue;
 }
 0x111271bd => {
  { let v: u8 = 0x0u8; cpu.w8(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x3au8); }
  if cpu.zf { pc = 0x11127203; continue; }
  pc = 0x111271c9; continue;
 }
 0x111271c9 => {
  { let v = 0x6u32; cpu.push(v); }
  { let v = 0x11189000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111271d6); f_11144d90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11127203; continue; }
  pc = 0x111271dd; continue;
 }
 0x111271dd => {
  { let v: u32 = 0x11176d24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x11127203; continue;
 }
 0x11127203 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  cpu.push(0x11127235); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1112725d; continue; }
  pc = 0x11127249; continue;
 }
 0x11127249 => {
  { let v = 0x112cb3e8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11127255); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11127263; continue;
 }
 0x1112725d => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  pc = 0x11127263; continue;
 }
 0x11127263 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1112738c; continue; }
  pc = 0x1112727a; continue;
 }
 0x1112727a => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11127281); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x11127294; continue; }
  pc = 0x11127288; continue;
 }
 0x11127288 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11127296; continue;
 }
 0x11127294 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11127296; continue;
 }
 0x11127296 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x111272f9; continue; }
  pc = 0x111272ad; continue;
 }
 0x111272ad => {
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x111272b4); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0x2u32; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111272e7; continue; }
  pc = 0x111272ca; continue;
 }
 0x111272ca => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x111272e7); f_11139ec9(cpu);
  pc = 0x111272e7; continue;
 }
 0x111272e7 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1112738c; continue;
 }
 0x111272f9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11127304; continue; }
  pc = 0x11127301; continue;
 }
 0x11127301 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x11127304; continue;
 }
 0x11127304 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11127317); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x3u32; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11127347; continue; }
  pc = 0x1112732d; continue;
 }
 0x1112732d => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11127345); f_11139ec9(cpu);
  pc = 0x11127349; continue;
 }
 0x11127347 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x11127349; continue;
 }
 0x11127349 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1112737b; continue; }
  pc = 0x1112735f; continue;
 }
 0x1112735f => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11127361; continue;
 }
 0x11127361 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x11127370); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11127361; continue; }
  pc = 0x1112737b; continue;
 }
 0x1112737b => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11127388; continue; }
  pc = 0x1112737f; continue;
 }
 0x1112737f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x11127388); cpu.call(t);
  pc = 0x11127388; continue;
 }
 0x11127388 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x1112738c; continue;
 }
 0x1112738c => {
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1112739a); f_1109d270(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x4u32; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x111273b6; continue; }
  pc = 0x111273ad; continue;
 }
 0x111273ad => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111273b6); f_11028600(cpu);
  pc = 0x111273b6; continue;
 }
 0x111273b6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x111273cb; continue; }
  pc = 0x111273c0; continue;
 }
 0x111273c0 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111273cb); f_11028600(cpu);
  pc = 0x111273cb; continue;
 }
 0x111273cb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x111273e0); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111273f7); f_11001840(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1112740b); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11127417); f_110a21f0(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11127420); f_111278a0(cpu);
  pc = 0x11127430; continue;
 }
 0x11127422 => {
  { let v = 0x1117f2b0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x11127428; continue;
 }
 0x11127428 => {
  cpu.push(0x1112742d); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11127430; continue;
 }
 0x11127430 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xbcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11127450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11127450); }
 let mut pc: u32 = 0x11127450;
 loop { match pc {
 0x11127450 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151e0bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11127492; continue; }
  pc = 0x1112746e; continue;
 }
 0x1112746e => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x11189008u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1112747d); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11127492 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11127499); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111274ba; continue; }
  pc = 0x111274ac; continue;
 }
 0x111274ac => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x111274b8); f_110a0530(cpu);
  pc = 0x111274bc; continue;
 }
 0x111274ba => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x111274bc; continue;
 }
 0x111274bc => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111274cc); f_110a21f0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111274e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111274e0); }
 let mut pc: u32 = 0x111274e0;
 loop { match pc {
 0x111274e0 => {
  cpu.push(0x111274e5); f_111274f0(cpu);
  pc = 0x11127520; continue;
 }
 0x11127520 => {
  { let v = 0x11127530u32; cpu.push(v); }
  cpu.push(0x1112752a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111274f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111274f0); }
 let mut pc: u32 = 0x111274f0;
 loop { match pc {
 0x111274f0 => {
  { let v = 0x204u32; cpu.push(v); }
  { let v = 0x11127550u32; cpu.push(v); }
  { let v = 0x11188760u32; cpu.push(v); }
  { let v = 0x1116f1e4u32; cpu.push(v); }
  { let v = 0x11188fc8u32; cpu.push(v); }
  { let v = 0x11189018u32; cpu.push(v); }
  { let v: u32 = 0x112cb318u32; cpu.ecx = v; }
  cpu.push(0x11127518); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11127530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11127530); }
 let mut pc: u32 = 0x11127530;
 loop { match pc {
 0x11065790 => {
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x1106579c; continue;
 }
 0x1106579c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110657da; continue; }
  pc = 0x110657c1; continue;
 }
 0x110657c1 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x110657d3; continue; }
  pc = 0x110657c6; continue;
 }
 0x110657c6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11192ad8u32); cpu.ecx = v; }
  pc = 0x110657d3; continue;
 }
 0x110657d3 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x110657c1; continue; }
  pc = 0x110657da; continue;
 }
 0x110657da => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110657f1; continue; }
  pc = 0x110657e1; continue;
 }
 0x110657e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110657e7); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110657f1; continue;
 }
 0x110657f1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11127530 => {
  { let v: u8 = cpu.r8(0x112cb1a1u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1112754e; continue; }
  pc = 0x1112753c; continue;
 }
 0x1112753c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112cb1a1u32, v); }
  { let v: u32 = 0x112cb318u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x1112754e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11127550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11127550); }
 let mut pc: u32 = 0x11127550;
 loop { match pc {
 0x11127550 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151e2bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x204u32; cpu.push(v); }
  cpu.push(0x11127570); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11127599; continue; }
  pc = 0x11127583; continue;
 }
 0x11127583 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1112758a); f_111275c0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11127599 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111275b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111275b0); }
 let mut pc: u32 = 0x111275b0;
 loop { match pc {
 0x111275b0 => {
  { let v: u32 = 0x112cb318u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111275c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111275c0); }
 let mut pc: u32 = 0x111275c0;
 loop { match pc {
 0x111275c0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151e5eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111275e6); f_1102a360(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1d8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1e0u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11158278u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1d0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11127618); f_110768b0(cpu);
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1d8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1e0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x112cb7bcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x111276ac; continue; }
  pc = 0x11127651; continue;
 }
 0x11127651 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x112cb7b0u32; cpu.ecx = v; }
  if cpu.zf { pc = 0x1112769c; continue; }
  pc = 0x1112765a; continue;
 }
 0x1112765a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x11127674; continue; }
  pc = 0x11127661; continue;
 }
 0x11127661 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edx)), cpu.ecx); }
  if !cpu.zf { pc = 0x1112766b; continue; }
  pc = 0x11127666; continue;
 }
 0x11127666 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1112769c; continue;
 }
 0x1112766b => {
  { let v: u32 = cpu.r32(0x112cb7b8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x11127674; continue;
 }
 0x11127674 => {
  { let v: u32 = cpu.r32(0x112cb7b4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112cb7b8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x112cb7b8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112cb7b4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x112cb7b8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x112cb7b4u32, v); }
  pc = 0x1112769c; continue;
 }
 0x1112769c => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x112cb7bcu32, v); }
  if cpu.zf { pc = 0x111276ac; continue; }
  pc = 0x111276a6; continue;
 }
 0x111276a6 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111276ac); f_1100c940(cpu);
  pc = 0x111276ac; continue;
 }
 0x111276ac => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi | 0x800u32; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx | 0x4000000u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x2u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111276ff); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1112771d; continue; }
  pc = 0x1112770f; continue;
 }
 0x1112770f => {
  { let v = 0x112cb1f8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1112771b); f_110a01f0(cpu);
  pc = 0x1112771f; continue;
 }
 0x1112771d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1112771f; continue;
 }
 0x1112771f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x38u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11127731); f_110a26b0(cpu);
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.eax = v; }
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11127741); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1112775f; continue; }
  pc = 0x11127751; continue;
 }
 0x11127751 => {
  { let v = 0x112cba40u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1112775d); f_110a01f0(cpu);
  pc = 0x11127761; continue;
 }
 0x1112775f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11127761; continue;
 }
 0x11127761 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x38u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11127773); f_110a26b0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11127790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11127790); }
 let mut pc: u32 = 0x11127790;
 loop { match pc {
 0x11127790 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11127798); f_111277b0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x111277a8; continue; }
  pc = 0x1112779f; continue;
 }
 0x1112779f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111277a5); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x111277a8; continue;
 }
 0x111277a8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111277b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111277b0); }
 let mut pc: u32 = 0x111277b0;
 loop { match pc {
 0x111277b0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151e78u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1112780f; continue; }
  pc = 0x111277e0; continue;
 }
 0x111277e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x11127805; continue; }
  pc = 0x111277e9; continue;
 }
 0x111277e9 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11127805; continue; }
  pc = 0x111277ed; continue;
 }
 0x111277ed => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111277fc; continue; }
  pc = 0x111277f3; continue;
 }
 0x111277f3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111277f9); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x111277fc; continue;
 }
 0x111277fc => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11127802); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11127805; continue;
 }
 0x11127805 => {
  { let v: u32 = 0x0u32; cpu.w32(0x1bcu32.wrapping_add(cpu.edi), v); }
  pc = 0x1112780f; continue;
 }
 0x1112780f => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1112781e); f_11074d50(cpu);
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
pub fn f_11127830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11127830); }
 let mut pc: u32 = 0x11127830;
 loop { match pc {
 0x11127830 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11127866; continue; }
  pc = 0x11127842; continue;
 }
 0x11127842 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11127866; continue; }
  pc = 0x11127849; continue;
 }
 0x11127849 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1112785c; continue; }
  pc = 0x1112784d; continue;
 }
 0x1112784d => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11127859); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1112785c; continue;
 }
 0x1112785c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11127864); f_1109daa0(cpu);
  pc = 0x11127877; continue;
 }
 0x11127866 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11127872); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11127877; continue;
 }
 0x11127877 => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11189024u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x1112788f); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111278a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111278a0); }
 let mut pc: u32 = 0x111278a0;
 loop { match pc {
 0x111278a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp & 0xfffffff8u32; cpu.esp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.push(0x111278b4); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196ac4u32); cpu.push(0x111278c5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111890e8u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x111278d1); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.push(0x111278dd); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116b780u32; cpu.push(v); }
  cpu.push(0x111278e8); f_110de100(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111890d8u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x111278f4); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x111890c8u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x11127905); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x111890c0u32; cpu.push(v); }
  cpu.push(0x1112791e); f_110de100(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111890b0u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x1112792a); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1118909cu32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x1112793b); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x64u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x60u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11189088u32; cpu.push(v); }
  cpu.push(0x11127964); f_110de100(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11189078u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x11127970); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196aacu32); cpu.push(0x11127980); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.edx)); cpu.push(0x11127990); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) / (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x1116b6d0u32; cpu.push(v); }
  cpu.push(0x111279ac); f_110de100(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11189064u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x111279b8); cpu.call(t);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11127a03; continue; }
  pc = 0x111279c2; continue;
 }
 0x111279c2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.push(0x111279cb); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196ac4u32); cpu.push(0x111279dc); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x111279f3); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x11189048u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11127a00); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x11127a03; continue;
 }
 0x11127a03 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11127a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11127a10); }
 let mut pc: u32 = 0x11127a10;
 loop { match pc {
 0x11127a10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp & 0xfffffff8u32; cpu.esp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x74u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x1ccu32.wrapping_add(cpu.esi)), 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x11127d9f; continue; }
  pc = 0x11127a2b; continue;
 }
 0x11127a2b => {
  { let v = cpu.rf32(0x90u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x94u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce594u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x11127b0a; continue; }
  pc = 0x11127ad5; continue;
 }
 0x11127ad5 => {
  { let v = cpu.rf32(0x112ce588u32); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11127b0a); f_1100ba10(cpu);
  pc = 0x11127b0a; continue;
 }
 0x11127b0a => {
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11127b69; continue; }
  pc = 0x11127b12; continue;
 }
 0x11127b12 => {
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce588u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce58cu32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11127b69); f_1100ba10(cpu);
  pc = 0x11127b69; continue;
 }
 0x11127b69 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11127bc8; continue; }
  pc = 0x11127b71; continue;
 }
 0x11127b71 => {
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce588u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce58cu32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11127bc8); f_1100ba10(cpu);
  pc = 0x11127bc8; continue;
 }
 0x11127bc8 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11127bf0); f_11008340(cpu);
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x74u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11127c2c); f_11008340(cpu);
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11127c6b); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11127cac); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11127ced); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1d8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11127d4d); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.push(0x11127d67); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x64u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x60u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11189088u32; cpu.push(v); }
  cpu.push(0x11127d90); f_110de100(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11189078u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x11127d9c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x11127d9f; continue;
 }
 0x11127d9f => {
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x112cba40u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11127db4); f_11012640(cpu);
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11127e71; continue; }
  pc = 0x11127dc2; continue;
 }
 0x11127dc2 => {
  { cpu.sub32(cpu.r32(0x112cb7bcu32), cpu.esi); }
  if !cpu.zf { pc = 0x11127e71; continue; }
  pc = 0x11127dce; continue;
 }
 0x11127dce => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x11127dd7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1d4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11127e71; continue; }
  pc = 0x11127deb; continue;
 }
 0x11127deb => {
  { let v = cpu.rf32(0x19cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1d4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) / (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x11189108u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11127e23); cpu.call(t);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x111721dcu32; cpu.push(v); }
  cpu.push(0x11127e33); f_110de100(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111890f8u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x11127e3f); cpu.call(t);
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1116b780u32; cpu.push(v); }
  cpu.push(0x11127e4a); f_110de100(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111890d8u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x11127e56); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x34u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11127e62); f_110ca680(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111890e8u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x11127e6e); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11127e71; continue;
 }
 0x11127e71 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11127e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11127e80); }
 let mut pc: u32 = 0x11127e80;
 loop { match pc {
 0x11127e80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x1ccu32.wrapping_add(cpu.esi)), 0x3u32); }
  if cpu.zf { pc = 0x11127ed3; continue; }
  pc = 0x11127e8c; continue;
 }
 0x11127e8c => {
  { let v: u32 = 0x1116df6cu32; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  if cpu.zf { pc = 0x11127ec1; continue; }
  pc = 0x11127e9a; continue;
 }
 0x11127e9a => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = 0x1116df6cu32; cpu.push(v); }
  cpu.push(0x11127eb2); f_11139d8d(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x11127ebd); f_1100ba10(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11127ec1 => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x11127ed3); f_1100ba10(cpu);
  pc = 0x11127ed3; continue;
 }
 0x11127ed3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11127ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11127ee0); }
 let mut pc: u32 = 0x11127ee0;
 loop { match pc {
 0x11127ee0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x80000003u32); cpu.eax = v; }
  if !cpu.sf { pc = 0x11127ef7; continue; }
  pc = 0x11127ef2; continue;
 }
 0x11127ef2 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0xfffffffcu32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11127ef7; continue;
 }
 0x11127ef7 => {
  { let v: u32 = 0x1116df6cu32; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11127f28; continue; }
  pc = 0x11127f0b; continue;
 }
 0x11127f0b => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = 0x1116df6cu32; cpu.push(v); }
  cpu.push(0x11127f23); f_11139d8d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x11127f3c; continue;
 }
 0x11127f28 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x11127f3c; continue;
 }
 0x11127f3c => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x11127f44); f_1100ba10(cpu);
  { let v: u32 = 0x1d8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x11127f66); cpu.call(t);
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11128025; continue; }
  pc = 0x11127f75; continue;
 }
 0x11127f75 => {
  pc = cpu.r32(0x11128034u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x11127f7c => {
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11127f8e); f_1102be60(cpu);
  { let v = 0x111891d8u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11127f99); cpu.call(t);
  { let v = 0x111891d0u32; cpu.push(v); }
  pc = 0x11128017; continue;
 }
 0x11127fa0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.edx)); cpu.push(0x11127fab); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11127fb3); f_1102a510(cpu);
  { let v = 0x111891b8u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11127fbe); cpu.call(t);
  { let v = 0x111891acu32; cpu.push(v); }
  pc = 0x11128017; continue;
 }
 0x11127fc5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x112cb4d8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.push(0x11127fd5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11127fdd); f_1102b5f0(cpu);
  { let v = 0x11189188u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11127fe8); cpu.call(t);
  { let v = 0x11189174u32; cpu.push(v); }
  pc = 0x11128017; continue;
 }
 0x11127fef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x112cb4d8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.edx)); cpu.push(0x11127fff); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11128007); f_1102b5f0(cpu);
  { let v = 0x11189150u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11128012); cpu.call(t);
  { let v = 0x11189138u32; cpu.push(v); }
  pc = 0x11128017; continue;
 }
 0x11128017 => {
  { let v = 0x11189124u32; cpu.push(v); }
  let t = cpu.r32(0x111969f8u32); cpu.push(0x11128022); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x11128025; continue;
 }
 0x11128025 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1112802e); f_111278a0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128034(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128034); }
 let mut pc: u32 = 0x11128034;
 loop { match pc {
 0x11128034 => {
  if (cpu.sf != cpu.of) { pc = 0x111280b5; continue; }
  pc = 0x11128036; continue;
 }
 0x11128036 => {
  { let v: u8 = cpu.adc8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xc511127fu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11128051; continue; }
  pc = 0x1112803f; continue;
 }
 0x1112803f => {
  { let v: u32 = cpu.adc32(cpu.edi, cpu.ebp); cpu.edi = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11128055; continue; }
  pc = 0x11128043; continue;
 }
 0x11128043 => {
  { let v: u32 = cpu.adc32(cpu.r32(0x90909090u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x90909090u32.wrapping_add(cpu.eax), v); }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151e98u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11128086); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x111280cd; continue; }
  pc = 0x111280a2; continue;
 }
 0x11128051 => {
  pc = cpu.r32(0xffffff98u32.wrapping_add(cpu.eax)); continue;
 }
 0x11128055 => {
  { let v: u32 = cpu.adc32(cpu.eax, 0xa16411u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x64u32.wrapping_add(cpu.eax)).wrapping_add((cpu.edx as u8)); cpu.w8(0x64u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32, v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11128086); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x111280cd; continue; }
  pc = 0x111280a2; continue;
 }
 0x111280a2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x111280cd; continue; }
  pc = 0x111280ae; continue;
 }
 0x111280ae => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x111280c1; continue; }
  pc = 0x111280b2; continue;
 }
 0x111280b2 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x111280be); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x111280c1; continue;
 }
 0x111280b5 => {
  { cpu.push(0x2b); }
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffffu32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0xffffffffu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.adc32(cpu.eax, 0x111969e4u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x111280c1; continue;
 }
 0x111280c1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111280c9); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x111280e2; continue;
 }
 0x111280cd => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111280da); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x111280e2; continue;
 }
 0x111280e2 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11128107; continue; }
  pc = 0x111280e6; continue;
 }
 0x111280e6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111280f2); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x111281aa; continue;
 }
 0x11128107 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11128160; continue; }
  pc = 0x1112810f; continue;
 }
 0x1112810f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x111281aa; continue; }
  pc = 0x11128117; continue;
 }
 0x11128117 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11128120); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x11128160; continue; }
  pc = 0x1112812a; continue;
 }
 0x1112812a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11128160; continue; }
  pc = 0x11128133; continue;
 }
 0x11128133 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11128151; continue; }
  pc = 0x1112813f; continue;
 }
 0x1112813f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1112813f; continue; }
  pc = 0x11128151; continue;
 }
 0x11128151 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x111281aa; continue;
 }
 0x11128160 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1112817c); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x111281aa; continue;
 }
 0x111281aa => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x111281b9); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196aa4u32); cpu.push(0x111281c9); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111281e8; continue; }
  pc = 0x111281d0; continue;
 }
 0x111281d0 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x111281db); f_1102a510(cpu);
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x111281e8); f_1102be60(cpu);
  pc = 0x111281e8; continue;
 }
 0x111281e8 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x111281f1); f_111278a0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1112822e; continue; }
  pc = 0x11128201; continue;
 }
 0x11128201 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x1112822e; continue; }
  pc = 0x11128212; continue;
 }
 0x11128212 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1112822e; continue; }
  pc = 0x11128216; continue;
 }
 0x11128216 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11128225; continue; }
  pc = 0x1112821c; continue;
 }
 0x1112821c => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11128222); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11128225; continue;
 }
 0x11128225 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1112822b); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1112822e; continue;
 }
 0x1112822e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128250); }
 let mut pc: u32 = 0x11128250;
 loop { match pc {
 0x11128250 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1112828c; continue; }
  pc = 0x1112825d; continue;
 }
 0x1112825d => {
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1d0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11128279); f_1102be60(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1112828c); f_111278a0(cpu);
  pc = 0x1112828c; continue;
 }
 0x1112828c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128290); }
 let mut pc: u32 = 0x11128290;
 loop { match pc {
 0x11128290 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x111282cc; continue; }
  pc = 0x1112829d; continue;
 }
 0x1112829d => {
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1d0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x111282b9); f_1102be60(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x111282cc); f_111278a0(cpu);
  pc = 0x111282cc; continue;
 }
 0x111282cc => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111282d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111282d0); }
 let mut pc: u32 = 0x111282d0;
 loop { match pc {
 0x111282d0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196aacu32); cpu.push(0x111282e5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1112839a; continue; }
  pc = 0x111282f6; continue;
 }
 0x111282f6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x1e4u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x178u32); cpu.edi = v; }
  { let v: u32 = 0x8u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11128342; continue; }
  pc = 0x1112831e; continue;
 }
 0x1112831e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11128342; continue; }
  pc = 0x11128325; continue;
 }
 0x11128325 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11128338; continue; }
  pc = 0x11128329; continue;
 }
 0x11128329 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11128335); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11128338; continue;
 }
 0x11128338 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128340); f_1109db90(cpu);
  pc = 0x11128357; continue;
 }
 0x11128342 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1112834e); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11128357; continue;
 }
 0x11128357 => {
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  cpu.push(0x11128362); f_11139dc4(cpu);
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if (cpu.sf != cpu.of) { pc = 0x1112836b; continue; }
  pc = 0x11128368; continue;
 }
 0x11128368 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  pc = 0x1112836b; continue;
 }
 0x1112836b => {
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ebp; cpu.idiv32(v); }
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11128379); f_1102a510(cpu);
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1d0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1112838a); f_1102be60(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1ccu32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x11128398); f_111278a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1112839a; continue;
 }
 0x1112839a => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111283a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111283a0); }
 let mut pc: u32 = 0x111283a0;
 loop { match pc {
 0x111283a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196aacu32); cpu.push(0x111283b4); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x1112840f; continue; }
  pc = 0x111283bd; continue;
 }
 0x111283bd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x1e4u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x178u32); cpu.edi = v; }
  { let v: u32 = 0x8u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.edx)); cpu.push(0x111283e0); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ebp; cpu.idiv32(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x111283ec); f_1102a510(cpu);
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1d0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x111283ff); f_1102be60(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1ccu32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1112840d); f_111278a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1112840f; continue;
 }
 0x1112840f => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128420); }
 let mut pc: u32 = 0x11128420;
 loop { match pc {
 0x11128420 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196aacu32); cpu.push(0x11128434); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x11128491; continue; }
  pc = 0x1112843d; continue;
 }
 0x1112843d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x1e4u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x178u32); cpu.edi = v; }
  { let v: u32 = 0x8u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.edx)); cpu.push(0x1112845e); cpu.call(t);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.sf { pc = 0x11128465; continue; }
  pc = 0x11128461; continue;
 }
 0x11128461 => {
  { let v: u32 = cpu.add32(cpu.eax, cpu.ebp); cpu.eax = v; }
  if cpu.sf { pc = 0x11128461; continue; }
  pc = 0x11128465; continue;
 }
 0x11128465 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11128470); f_1102a510(cpu);
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1d0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x11128481); f_1102be60(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1ccu32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1112848f); f_111278a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11128491; continue;
 }
 0x11128491 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111284a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111284a0); }
 let mut pc: u32 = 0x111284a0;
 loop { match pc {
 0x111284a0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153360u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1a4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.push(0x111284bc); f_111278a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111284c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111284c0); }
 let mut pc: u32 = 0x111284c0;
 loop { match pc {
 0x111284c0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153360u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1a4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.push(0x111284dc); f_111278a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111284e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111284e0); }
 let mut pc: u32 = 0x111284e0;
 loop { match pc {
 0x111284e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11128549; continue; }
  pc = 0x111284f0; continue;
 }
 0x111284f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11128549; continue; }
  pc = 0x111284f7; continue;
 }
 0x111284f7 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1112851b; continue; }
  pc = 0x111284fc; continue;
 }
 0x111284fc => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x11128511; continue; }
  pc = 0x11128501; continue;
 }
 0x11128501 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1112850e); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11128511; continue;
 }
 0x11128511 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128519); f_1109db90(cpu);
  pc = 0x11128531; continue;
 }
 0x1112851b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128528); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x11128531; continue;
 }
 0x11128531 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x1a4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.push(0x11128543); f_111278a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11128549 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x111891ecu32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11128563); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128570); }
 let mut pc: u32 = 0x11128570;
 loop { match pc {
 0x11128570 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x111285e9; continue; }
  pc = 0x11128580; continue;
 }
 0x11128580 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111285e9; continue; }
  pc = 0x11128587; continue;
 }
 0x11128587 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x111285ab; continue; }
  pc = 0x1112858c; continue;
 }
 0x1112858c => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x111285a1; continue; }
  pc = 0x11128591; continue;
 }
 0x11128591 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1112859e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x111285a1; continue;
 }
 0x111285a1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111285a9); f_1109db90(cpu);
  pc = 0x111285c1; continue;
 }
 0x111285ab => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111285b8); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x111285c1; continue;
 }
 0x111285c1 => {
  { let v = cpu.st(0); cpu.wf32(0x90u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x111285e9); cpu.call(t);
  pc = 0x111285e9; continue;
 }
 0x111285e9 => {
  { let v = cpu.rf32(0x90u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x111891fcu32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11128600); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128610); }
 let mut pc: u32 = 0x11128610;
 loop { match pc {
 0x11128610 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1112868d; continue; }
  pc = 0x11128620; continue;
 }
 0x11128620 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1112868d; continue; }
  pc = 0x11128627; continue;
 }
 0x11128627 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1112864b; continue; }
  pc = 0x1112862c; continue;
 }
 0x1112862c => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x11128641; continue; }
  pc = 0x11128631; continue;
 }
 0x11128631 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1112863e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11128641; continue;
 }
 0x11128641 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11128649); f_1109db90(cpu);
  pc = 0x11128661; continue;
 }
 0x1112864b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11128658); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11128661; continue;
 }
 0x11128661 => {
  { let v = cpu.st(0); cpu.wf32(0x8cu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x1112868d); cpu.call(t);
  pc = 0x1112868d; continue;
 }
 0x1112868d => {
  { let v = cpu.rf32(0x8cu32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11189208u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x111286a4); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111286b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111286b0); }
 let mut pc: u32 = 0x111286b0;
 loop { match pc {
 0x111286b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11128729; continue; }
  pc = 0x111286c0; continue;
 }
 0x111286c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11128729; continue; }
  pc = 0x111286c7; continue;
 }
 0x111286c7 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x111286eb; continue; }
  pc = 0x111286cc; continue;
 }
 0x111286cc => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x111286e1; continue; }
  pc = 0x111286d1; continue;
 }
 0x111286d1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x111286de); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x111286e1; continue;
 }
 0x111286e1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111286e9); f_1109db90(cpu);
  pc = 0x11128701; continue;
 }
 0x111286eb => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111286f8); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11128701; continue;
 }
 0x11128701 => {
  { let v = cpu.st(0); cpu.wf32(0x94u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x11128729); cpu.call(t);
  pc = 0x11128729; continue;
 }
 0x11128729 => {
  { let v = cpu.rf32(0x94u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11189214u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11128740); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128750); }
 let mut pc: u32 = 0x11128750;
 loop { match pc {
 0x11128750 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11128872; continue; }
  pc = 0x11128764; continue;
 }
 0x11128764 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11128872; continue; }
  pc = 0x11128770; continue;
 }
 0x11128770 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11128794; continue; }
  pc = 0x11128775; continue;
 }
 0x11128775 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1112878a; continue; }
  pc = 0x1112877a; continue;
 }
 0x1112877a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11128787); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1112878a; continue;
 }
 0x1112878a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11128792); f_1109db90(cpu);
  pc = 0x111287aa; continue;
 }
 0x11128794 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111287a1); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x111287aa; continue;
 }
 0x111287aa => {
  { let v = cpu.st(0); cpu.wf32(0x8cu32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x111287e1; continue; }
  pc = 0x111287b7; continue;
 }
 0x111287b7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x111287e1; continue; }
  pc = 0x111287bf; continue;
 }
 0x111287bf => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x111287d4; continue; }
  pc = 0x111287c4; continue;
 }
 0x111287c4 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x111287d1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x111287d4; continue;
 }
 0x111287d4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x111287df); f_1109db90(cpu);
  pc = 0x111287f7; continue;
 }
 0x111287e1 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111287ee); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x111287f7; continue;
 }
 0x111287f7 => {
  { let v = cpu.st(0); cpu.wf32(0x90u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11128831; continue; }
  pc = 0x11128809; continue;
 }
 0x11128809 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11128831; continue; }
  pc = 0x11128810; continue;
 }
 0x11128810 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11128824; continue; }
  pc = 0x11128814; continue;
 }
 0x11128814 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11128821); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11128824; continue;
 }
 0x11128824 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x1112882f); f_1109db90(cpu);
  pc = 0x11128846; continue;
 }
 0x11128831 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1112883d); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11128846; continue;
 }
 0x11128846 => {
  { let v = cpu.st(0); cpu.wf32(0x94u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x11128872); cpu.call(t);
  pc = 0x11128872; continue;
 }
 0x11128872 => {
  { let v = cpu.rf32(0x94u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x90u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8cu32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11189220u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x111288a1); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111288b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111288b0); }
 let mut pc: u32 = 0x111288b0;
 loop { match pc {
 0x111288b0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11151efcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x50u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = 0x204u32; cpu.push(v); }
  cpu.push(0x111288d8); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111288f8; continue; }
  pc = 0x111288e9; continue;
 }
 0x111288e9 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x111288f0); f_111275c0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x111288fe; continue;
 }
 0x111288f8 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  pc = 0x111288fe; continue;
 }
 0x111288fe => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11128940; continue; }
  pc = 0x11128918; continue;
 }
 0x11128918 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x11128940; continue; }
  pc = 0x1112891f; continue;
 }
 0x1112891f => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x11128933; continue; }
  pc = 0x11128923; continue;
 }
 0x11128923 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11128930); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11128933; continue;
 }
 0x11128933 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1112893e); f_1109d800(cpu);
  pc = 0x11128954; continue;
 }
 0x11128940 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1112894c); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x11128954; continue;
 }
 0x11128954 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x1112895c); cpu.call(t);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11128963); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x1u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11128986; continue; }
  pc = 0x11128976; continue;
 }
 0x11128976 => {
  { let v = 0x11193d98u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11128982); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x11128988; continue;
 }
 0x11128986 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x11128988; continue;
 }
 0x11128988 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x111289d4; continue; }
  pc = 0x11128997; continue;
 }
 0x11128997 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x1112899e); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.ebp; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111289c0; continue; }
  pc = 0x111289af; continue;
 }
 0x111289af => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x111289bc); f_11028fc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x111289c2; continue;
 }
 0x111289c0 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x111289c2; continue;
 }
 0x111289c2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x111289d4); f_11028600(cpu);
  pc = 0x111289d4; continue;
 }
 0x111289d4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111289e2); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x111289fc; continue; }
  pc = 0x111289f3; continue;
 }
 0x111289f3 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111289fc); f_11028600(cpu);
  pc = 0x111289fc; continue;
 }
 0x111289fc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x11128a11; continue; }
  pc = 0x11128a06; continue;
 }
 0x11128a06 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11128a11); f_11028600(cpu);
  pc = 0x11128a11; continue;
 }
 0x11128a11 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x11128a26); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x11128a42; continue; }
  pc = 0x11128a39; continue;
 }
 0x11128a39 => {
  cpu.push(0x11128a3e); f_11006d80(cpu);
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x11128a42; continue;
 }
 0x11128a42 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11128a53); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x11128a85; continue; }
  pc = 0x11128a5a; continue;
 }
 0x11128a5a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11128a85; continue; }
  pc = 0x11128a66; continue;
 }
 0x11128a66 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11128a79; continue; }
  pc = 0x11128a6a; continue;
 }
 0x11128a6a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11128a76); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11128a79; continue;
 }
 0x11128a79 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128a81); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x11128a9a; continue;
 }
 0x11128a85 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128a92); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  pc = 0x11128a9a; continue;
 }
 0x11128a9a => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebx)), cpu.ebp); }
  if !cpu.zf { pc = 0x11128adc; continue; }
  pc = 0x11128a9f; continue;
 }
 0x11128a9f => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11128aa6); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = 0x5u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11128ac8; continue; }
  pc = 0x11128abb; continue;
 }
 0x11128abb => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11128ac4); f_11028fc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x11128aca; continue;
 }
 0x11128ac8 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11128aca; continue;
 }
 0x11128aca => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x11128adc); f_11028600(cpu);
  pc = 0x11128adc; continue;
 }
 0x11128adc => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11128ae6); f_1109d270(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x6u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x11128afe; continue; }
  pc = 0x11128af5; continue;
 }
 0x11128af5 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11128afe); f_11028600(cpu);
  pc = 0x11128afe; continue;
 }
 0x11128afe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x11128b13; continue; }
  pc = 0x11128b08; continue;
 }
 0x11128b08 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11128b13); f_11028600(cpu);
  pc = 0x11128b13; continue;
 }
 0x11128b13 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x11128b28); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = 0x7u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x11128b46; continue; }
  pc = 0x11128b3d; continue;
 }
 0x11128b3d => {
  cpu.push(0x11128b42); f_11006d80(cpu);
  { let v: u32 = cpu.ebp; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  pc = 0x11128b46; continue;
 }
 0x11128b46 => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11128b57); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11128b61); f_110a21f0(cpu);
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x5cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128b80); }
 let mut pc: u32 = 0x11128b80;
 loop { match pc {
 0x11128b80 => {
  { let v: u32 = cpu.r32(0x112cb7bcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11128be4; continue; }
  pc = 0x11128b89; continue;
 }
 0x11128b89 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x112cb7b0u32; cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.zf { pc = 0x11128bb1; continue; }
  pc = 0x11128b96; continue;
 }
 0x11128b96 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if !cpu.zf { pc = 0x11128ba8; continue; }
  pc = 0x11128b9f; continue;
 }
 0x11128b9f => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x11128bd9; continue;
 }
 0x11128ba8 => {
  { let v: u32 = cpu.r32(0x112cb7b8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x11128bb1; continue;
 }
 0x11128bb1 => {
  { let v: u32 = cpu.r32(0x112cb7b4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112cb7b8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x112cb7b8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112cb7b4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x112cb7b8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x112cb7b4u32, v); }
  pc = 0x11128bd9; continue;
 }
 0x11128bd9 => {
  { let v: u32 = 0x0u32; cpu.w32(0x112cb7bcu32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11128be4; continue;
 }
 0x11128be4 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  cpu.push(0x11128bf2); f_11012640(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x112cb488u32; cpu.push(v); }
  { let v: u32 = 0x112cb7a8u32; cpu.ecx = v; }
  cpu.push(0x11128c05); f_11012640(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128c10); }
 let mut pc: u32 = 0x11128c10;
 loop { match pc {
 0x11128c10 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xf0u32.wrapping_add(cpu.ecx)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x11128c22; continue;
 }
 0x11128c22 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11128c6c; continue; }
  pc = 0x11128c28; continue;
 }
 0x11128c28 => {
  if (cpu.sf != cpu.of) { pc = 0x11128c32; continue; }
  pc = 0x11128c2a; continue;
 }
 0x11128c2a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x11128c43; continue; }
  pc = 0x11128c32; continue;
 }
 0x11128c32 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11128c40); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11128c43; continue;
 }
 0x11128c43 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  cpu.push(0x11128c69); f_11012640(cpu);
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  if cpu.zf { pc = 0x11128c75; continue; }
  pc = 0x11128c6c; continue;
 }
 0x11128c6c => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x8u32); }
  if (cpu.sf != cpu.of) { pc = 0x11128c22; continue; }
  pc = 0x11128c75; continue;
 }
 0x11128c75 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128c80); }
 let mut pc: u32 = 0x11128c80;
 loop { match pc {
 0x11128c80 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11128dd5; continue; }
  pc = 0x11128c98; continue;
 }
 0x11128c98 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11128dd5; continue; }
  pc = 0x11128ca3; continue;
 }
 0x11128ca3 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11128cc7; continue; }
  pc = 0x11128ca8; continue;
 }
 0x11128ca8 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x11128cbd; continue; }
  pc = 0x11128cad; continue;
 }
 0x11128cad => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11128cba); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11128cbd; continue;
 }
 0x11128cbd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128cc5); f_1109db90(cpu);
  pc = 0x11128cdd; continue;
 }
 0x11128cc7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128cd4); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11128cdd; continue;
 }
 0x11128cdd => {
  { let v = cpu.st(0); cpu.wf32(0x80u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  if cpu.zf { pc = 0x11128d1d; continue; }
  pc = 0x11128cf5; continue;
 }
 0x11128cf5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11128d1d; continue; }
  pc = 0x11128cfc; continue;
 }
 0x11128cfc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11128d10; continue; }
  pc = 0x11128d00; continue;
 }
 0x11128d00 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11128d0d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11128d10; continue;
 }
 0x11128d10 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x11128d1b); f_1109db90(cpu);
  pc = 0x11128d32; continue;
 }
 0x11128d1d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128d29); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11128d32; continue;
 }
 0x11128d32 => {
  { let v = cpu.st(0); cpu.wf32(0x84u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11128d6c; continue; }
  pc = 0x11128d44; continue;
 }
 0x11128d44 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11128d6c; continue; }
  pc = 0x11128d4b; continue;
 }
 0x11128d4b => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11128d5f; continue; }
  pc = 0x11128d4f; continue;
 }
 0x11128d4f => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11128d5c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11128d5f; continue;
 }
 0x11128d5f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x11128d6a); f_1109db90(cpu);
  pc = 0x11128d81; continue;
 }
 0x11128d6c => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128d78); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11128d81; continue;
 }
 0x11128d81 => {
  { let v = cpu.st(0); cpu.wf32(0x88u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.push(0x11128da5); cpu.call(t);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1e0u32.wrapping_add(cpu.esi), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1d8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1dcu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11128dd5); f_111278a0(cpu);
  pc = 0x11128dd5; continue;
 }
 0x11128dd5 => {
  { let v = cpu.rf32(0x88u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x84u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x80u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11189238u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x11128e04); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128e20); }
 let mut pc: u32 = 0x11128e20;
 loop { match pc {
 0x11128e20 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1e4u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.esi, 0x178u32); cpu.esi = v; }
  { let v: u32 = 0x8u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128e40); }
 let mut pc: u32 = 0x11128e40;
 loop { match pc {
 0x11128e40 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128e4e); f_111251a0(cpu);
  { let v: u32 = cpu.add32(cpu.esi, 0x8u32); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11128e59); f_1102e130(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128e60); }
 let mut pc: u32 = 0x11128e60;
 loop { match pc {
 0x11128e60 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11128e6e); f_11029b30(cpu);
  { let v: u32 = 0x1c0u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11128e7c); f_1102df40(cpu);
  { let v: u32 = 0x194u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11128e8a); f_1102e300(cpu);
  { let v: u32 = 0x198u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11128e98); f_1102e300(cpu);
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11128ea6); f_1102dec0(cpu);
  { let v: u32 = 0x1a0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11128eb4); f_1102dec0(cpu);
  { let v: u32 = 0x1a4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11128ec2); f_1102dec0(cpu);
  { let v: u32 = 0x1a8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11128ed0); f_1102dec0(cpu);
  { let v: u32 = 0x1b4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11128ede); f_1102dec0(cpu);
  { let v: u32 = 0x1b8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11128eec); f_1102dec0(cpu);
  { let v: u32 = 0x1acu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11128efa); f_1102dec0(cpu);
  { let v: u32 = 0x1b0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11128f08); f_1102dec0(cpu);
  { let v: u32 = 0x1bcu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11128f16); f_1102e450(cpu);
  { let v: u32 = 0x1ccu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11128f24); f_1102dec0(cpu);
  { let v: u32 = 0x1d0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11128f32); f_1102dec0(cpu);
  { let v: u32 = 0x1d4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11128f40); f_1102dec0(cpu);
  { let v: u32 = 0x1d8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11128f4e); f_1102df40(cpu);
  { let v: u32 = cpu.add32(cpu.esi, 0x1e4u32); cpu.esi = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11128f5e); f_1102e400(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128f70); }
 let mut pc: u32 = 0x11128f70;
 loop { match pc {
 0x11128f70 => {
  cpu.push(0x11128f75); f_11128f80(cpu);
  pc = 0x11128fb0; continue;
 }
 0x11128fb0 => {
  { let v = 0x11128fc0u32; cpu.push(v); }
  cpu.push(0x11128fba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11128f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11128f80); }
 let mut pc: u32 = 0x11128f80;
 loop { match pc {
 0x11128f80 => {
  { let v = 0x11189400u32; cpu.push(v); }
  { let v = 0x111893f8u32; cpu.push(v); }
  { let v = 0x1116b5ccu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116fe60u32; cpu.push(v); }
  { let v: u32 = 0x112cbef8u32; cpu.ecx = v; }
  cpu.push(0x11128fa0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
