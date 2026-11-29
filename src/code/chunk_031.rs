#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_1109ce10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ce10); }
 let mut pc: u32 = 0x1109ce10;
 loop { match pc {
 0x1109ce10 => {
  { let v = 0x1118fd24u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x11179bf4u32; cpu.push(v); }
  { let v: u32 = 0x111a8530u32; cpu.ecx = v; }
  cpu.push(0x1109ce2a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109ce40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ce40); }
 let mut pc: u32 = 0x1109ce40;
 loop { match pc {
 0x1109ce40 => {
  { let v: u32 = 0x111a8530u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109ce50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ce50); }
 let mut pc: u32 = 0x1109ce50;
 loop { match pc {
 0x1109ce50 => {
  cpu.push(0x1109ce55); f_1109ce60(cpu);
  pc = 0x1109ce80; continue;
 }
 0x1109ce80 => {
  { let v = 0x1109ce90u32; cpu.push(v); }
  cpu.push(0x1109ce8a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109ce60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ce60); }
 let mut pc: u32 = 0x1109ce60;
 loop { match pc {
 0x1109ce60 => {
  { let v = 0x1118fd24u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x11179c04u32; cpu.push(v); }
  { let v: u32 = 0x111a8490u32; cpu.ecx = v; }
  cpu.push(0x1109ce7a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109ce90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ce90); }
 let mut pc: u32 = 0x1109ce90;
 loop { match pc {
 0x1109ce90 => {
  { let v: u32 = 0x111a8490u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109cea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109cea0); }
 let mut pc: u32 = 0x1109cea0;
 loop { match pc {
 0x1109cea0 => {
  cpu.push(0x1109cea5); f_1109ceb0(cpu);
  pc = 0x1109ced0; continue;
 }
 0x1109ced0 => {
  { let v = 0x1109cee0u32; cpu.push(v); }
  cpu.push(0x1109ceda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109ceb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ceb0); }
 let mut pc: u32 = 0x1109ceb0;
 loop { match pc {
 0x1109ceb0 => {
  { let v = 0x1118fd24u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x11179c14u32; cpu.push(v); }
  { let v: u32 = 0x111a8410u32; cpu.ecx = v; }
  cpu.push(0x1109ceca); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109cee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109cee0); }
 let mut pc: u32 = 0x1109cee0;
 loop { match pc {
 0x1109cee0 => {
  { let v: u32 = 0x111a8410u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109cef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109cef0); }
 let mut pc: u32 = 0x1109cef0;
 loop { match pc {
 0x1109cef0 => {
  cpu.push(0x1109cef5); f_1109cf00(cpu);
  pc = 0x1109cf30; continue;
 }
 0x1109cf30 => {
  { let v = 0x1109cf40u32; cpu.push(v); }
  cpu.push(0x1109cf3a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109cf00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109cf00); }
 let mut pc: u32 = 0x1109cf00;
 loop { match pc {
 0x1109cf00 => {
  { let v = 0x194u32; cpu.push(v); }
  { let v = 0x1109cf60u32; cpu.push(v); }
  { let v = 0x11179b98u32; cpu.push(v); }
  { let v = 0x1116f1f4u32; cpu.push(v); }
  { let v = 0x11175d44u32; cpu.push(v); }
  { let v = 0x11179c20u32; cpu.push(v); }
  { let v: u32 = 0x111a8460u32; cpu.ecx = v; }
  cpu.push(0x1109cf28); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109cf40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109cf40); }
 let mut pc: u32 = 0x1109cf40;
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
 0x1109cf40 => {
  { let v: u8 = cpu.r8(0x111a8318u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109cf5e; continue; }
  pc = 0x1109cf4c; continue;
 }
 0x1109cf4c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8318u32, v); }
  { let v: u32 = 0x111a8460u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x1109cf5e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109cf60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109cf60); }
 let mut pc: u32 = 0x1109cf60;
 loop { match pc {
 0x1109cf60 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c14bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x194u32; cpu.push(v); }
  cpu.push(0x1109cf80); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1109cfa9; continue; }
  pc = 0x1109cf93; continue;
 }
 0x1109cf93 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1109cf9a); f_1109cfd0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1109cfa9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109cfc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109cfc0); }
 let mut pc: u32 = 0x1109cfc0;
 loop { match pc {
 0x1109cfc0 => {
  { let v: u32 = 0x111a8460u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109cfd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109cfd0); }
 let mut pc: u32 = 0x1109cfd0;
 loop { match pc {
 0x1109cfd0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c173u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109cff4); f_11074900(cpu);
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11155550u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1109d009); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x1u8; cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1109d027; continue; }
  pc = 0x1109d019; continue;
 }
 0x1109d019 => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1109d025); f_110a01f0(cpu);
  pc = 0x1109d029; continue;
 }
 0x1109d027 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1109d029; continue;
 }
 0x1109d029 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109d03a); f_110a26b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d050); }
 let mut pc: u32 = 0x1109d050;
 loop { match pc {
 0x1109d050 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1109d058); f_110a3a20(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x1109d068; continue; }
  pc = 0x1109d05f; continue;
 }
 0x1109d05f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1109d065); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x1109d068; continue;
 }
 0x1109d068 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d070); }
 let mut pc: u32 = 0x1109d070;
 loop { match pc {
 0x1109d070 => {
  cpu.push(0x1109d075); f_1109d080(cpu);
  pc = 0x1109d0a0; continue;
 }
 0x1109d0a0 => {
  { let v = 0x1109d0b0u32; cpu.push(v); }
  cpu.push(0x1109d0aa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d080); }
 let mut pc: u32 = 0x1109d080;
 loop { match pc {
 0x1109d080 => {
  { let v = 0x11179c60u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11179c50u32; cpu.push(v); }
  { let v: u32 = 0x111a8750u32; cpu.ecx = v; }
  cpu.push(0x1109d09a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d0b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d0b0); }
 let mut pc: u32 = 0x1109d0b0;
 loop { match pc {
 0x1109d0b0 => {
  { let v: u32 = 0x111a8750u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d0c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d0c0); }
 let mut pc: u32 = 0x1109d0c0;
 loop { match pc {
 0x1109d0c0 => {
  cpu.push(0x1109d0c5); f_1109d0d0(cpu);
  pc = 0x1109d0f0; continue;
 }
 0x1109d0f0 => {
  { let v = 0x1109d100u32; cpu.push(v); }
  cpu.push(0x1109d0fa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d0d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d0d0); }
 let mut pc: u32 = 0x1109d0d0;
 loop { match pc {
 0x1109d0d0 => {
  { let v = 0x11179c8cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11179c84u32; cpu.push(v); }
  { let v: u32 = 0x111a86d0u32; cpu.ecx = v; }
  cpu.push(0x1109d0ea); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d100); }
 let mut pc: u32 = 0x1109d100;
 loop { match pc {
 0x1109d100 => {
  { let v: u32 = 0x111a86d0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d110); }
 let mut pc: u32 = 0x1109d110;
 loop { match pc {
 0x1109d110 => {
  cpu.push(0x1109d115); f_1109d120(cpu);
  pc = 0x1109d130; continue;
 }
 0x1109d130 => {
  { let v = 0x1109d140u32; cpu.push(v); }
  cpu.push(0x1109d13a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d120); }
 let mut pc: u32 = 0x1109d120;
 loop { match pc {
 0x1109d120 => {
  { let v: u32 = 0x111a87a0u32; cpu.ecx = v; }
  f_110a0190(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d140); }
 let mut pc: u32 = 0x1109d140;
 loop { match pc {
 0x1109d140 => {
  { let v: u32 = 0x111a87a0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d150); }
 let mut pc: u32 = 0x1109d150;
 loop { match pc {
 0x1109d150 => {
  cpu.push(0x1109d155); f_1109d160(cpu);
  pc = 0x1109d170; continue;
 }
 0x1109d170 => {
  { let v = 0x1109d180u32; cpu.push(v); }
  cpu.push(0x1109d17a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d160); }
 let mut pc: u32 = 0x1109d160;
 loop { match pc {
 0x1109d160 => {
  { let v: u32 = 0x111a8828u32; cpu.ecx = v; }
  f_110a0190(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d180); }
 let mut pc: u32 = 0x1109d180;
 loop { match pc {
 0x1109d180 => {
  { let v: u32 = 0x111a8828u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d190); }
 let mut pc: u32 = 0x1109d190;
 loop { match pc {
 0x1109d190 => {
  cpu.push(0x1109d195); f_1109d1a0(cpu);
  pc = 0x1109d1b0; continue;
 }
 0x1109d1b0 => {
  { let v = 0x1109d1c0u32; cpu.push(v); }
  cpu.push(0x1109d1ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d1a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d1a0); }
 let mut pc: u32 = 0x1109d1a0;
 loop { match pc {
 0x1109d1a0 => {
  { let v: u32 = 0x111a8628u32; cpu.ecx = v; }
  f_110a0190(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d1c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d1c0); }
 let mut pc: u32 = 0x1109d1c0;
 loop { match pc {
 0x1109d1c0 => {
  { let v: u32 = 0x111a8628u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d1d0); }
 let mut pc: u32 = 0x1109d1d0;
 loop { match pc {
 0x1109d1d0 => {
  cpu.push(0x1109d1d5); f_1109d1e0(cpu);
  pc = 0x1109d1f0; continue;
 }
 0x1109d1f0 => {
  { let v = 0x1109d200u32; cpu.push(v); }
  cpu.push(0x1109d1fa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d1e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d1e0); }
 let mut pc: u32 = 0x1109d1e0;
 loop { match pc {
 0x1109d1e0 => {
  { let v: u32 = 0x111a8678u32; cpu.ecx = v; }
  f_110a0190(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d200); }
 let mut pc: u32 = 0x1109d200;
 loop { match pc {
 0x1109d200 => {
  { let v: u32 = 0x111a8678u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d210); }
 let mut pc: u32 = 0x1109d210;
 loop { match pc {
 0x1109d210 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x400u32); cpu.esp = v; }
  { let v: u32 = 0x40cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1109d22d); f_1113a0af(cpu);
  { let v: u32 = cpu.r32(0x410u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109d250; continue; }
  pc = 0x1109d23b; continue;
 }
 0x1109d23b => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109d246); f_1113a250(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x400u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1109d250 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x1109d25b); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x400u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d270); }
 let mut pc: u32 = 0x1109d270;
 loop { match pc {
 0x1109d270 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c193u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109d295); f_11065c60(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.ebp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1109d2ac); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.edi), v); }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  { let v: u8 = 0x1u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11153254u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if !cpu.zf { pc = 0x1109d2d5; continue; }
  pc = 0x1109d2d0; continue;
 }
 0x1109d2d0 => {
  { let v: u32 = 0x1118fd24u32; cpu.ebx = v; }
  pc = 0x1109d2d5; continue;
 }
 0x1109d2d5 => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  { let v: u16 = 0x7ffeu16; cpu.w16(0xau32.wrapping_add(cpu.edi), v); }
  if !cpu.zf { pc = 0x1109d2fc; continue; }
  pc = 0x1109d2df; continue;
 }
 0x1109d2df => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109d2e9); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1109d39c; continue;
 }
 0x1109d2fc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1109d352; continue; }
  pc = 0x1109d303; continue;
 }
 0x1109d303 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1109d39c; continue; }
  pc = 0x1109d30b; continue;
 }
 0x1109d30b => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109d312); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x1109d352; continue; }
  pc = 0x1109d31b; continue;
 }
 0x1109d31b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109d352; continue; }
  pc = 0x1109d324; continue;
 }
 0x1109d324 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1109d341; continue; }
  pc = 0x1109d330; continue;
 }
 0x1109d330 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109d330; continue; }
  pc = 0x1109d341; continue;
 }
 0x1109d341 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1109d39c; continue;
 }
 0x1109d352 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109d36c); f_11116d20(cpu);
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1109d39c; continue;
 }
 0x1109d39c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  cpu.push(0x1109d3a7); f_110e7820(cpu);
  { let v: u8 = cpu.neg8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x6u32; cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d3d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d3d0); }
 let mut pc: u32 = 0x1109d3d0;
 loop { match pc {
 0x1109d3d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c1b3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109d3f5); f_11065c60(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1109d40b); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x11153254u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = 0x7ffeu16; cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.sf { pc = 0x1109d464; continue; }
  pc = 0x1109d443; continue;
 }
 0x1109d443 => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x1109d464; continue; }
  pc = 0x1109d447; continue;
 }
 0x1109d447 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1109d457; continue; }
  pc = 0x1109d44e; continue;
 }
 0x1109d44e => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109d454); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109d457; continue;
 }
 0x1109d457 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1109d45d); f_111398cf(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109d464; continue;
 }
 0x1109d464 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109d477); f_110e7820(cpu);
  { let v: u8 = cpu.neg8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x6u32; cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d4a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d4a0); }
 let mut pc: u32 = 0x1109d4a0;
 loop { match pc {
 0x1109d4a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c1c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109d4c4); f_11065c60(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1109d4da); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x11153254u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = 0x5u16; cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = 0x7ffbu16; cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1109d50b; continue; }
  pc = 0x1109d503; continue;
 }
 0x1109d503 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1109d512; continue;
 }
 0x1109d50b => {
  { let v: u32 = 0x3ffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1109d512; continue;
 }
 0x1109d512 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d530); }
 let mut pc: u32 = 0x1109d530;
 loop { match pc {
 0x1109d530 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109d543); f_1102de80(cpu);
  { let v: u32 = 0xau32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1109d54e); f_1102de80(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1109d559); f_1102e450(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109d564); f_1102df40(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1109d56f); f_1102dec0(cpu);
  { let v: u32 = cpu.add32(cpu.esi, 0x20u32); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1109d57a); f_1102dec0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d580); }
 let mut pc: u32 = 0x1109d580;
 loop { match pc {
 0x1109d580 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1109d7de; continue; }
  pc = 0x1109d592; continue;
 }
 0x1109d592 => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x4u32); }
  { let v = cpu.edi; cpu.push(v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109d7cd; continue; }
  pc = 0x1109d5a3; continue;
 }
 0x1109d5a3 => {
  pc = cpu.r32(0x1109d7e8u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1109d5aa => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179cd0u32; cpu.push(v); }
  cpu.push(0x1109d5cf); f_110de100(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1109d602; continue; }
  pc = 0x1109d5db; continue;
 }
 0x1109d5db => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1109d5e5); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.ebp)), 0xfeu8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109d602 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109d65b; continue; }
  pc = 0x1109d608; continue;
 }
 0x1109d608 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109d620); f_11116d20(cpu);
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
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.ebp)), 0xfeu8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109d65b => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1109d7cd; continue; }
  pc = 0x1109d663; continue;
 }
 0x1109d663 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1109d66a); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1109d6e7; continue; }
  pc = 0x1109d672; continue;
 }
 0x1109d672 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109d6e7; continue; }
  pc = 0x1109d67b; continue;
 }
 0x1109d67b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1109d778; continue; }
  pc = 0x1109d68b; continue;
 }
 0x1109d68b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109d68b; continue; }
  pc = 0x1109d69b; continue;
 }
 0x1109d69b => {
  pc = 0x1109d778; continue;
 }
 0x1109d6a0 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1116b780u32; cpu.push(v); }
  cpu.push(0x1109d6ae); f_110de100(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1109d6e1; continue; }
  pc = 0x1109d6ba; continue;
 }
 0x1109d6ba => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1109d6c4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.ebp)), 0xfeu8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109d6e1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109d73c; continue; }
  pc = 0x1109d6e7; continue;
 }
 0x1109d6e7 => {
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
  cpu.push(0x1109d701); f_11116d20(cpu);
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
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.ebp)), 0xfeu8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109d73c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1109d7cd; continue; }
  pc = 0x1109d744; continue;
 }
 0x1109d744 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1109d74b); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1109d6e7; continue; }
  pc = 0x1109d753; continue;
 }
 0x1109d753 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109d6e7; continue; }
  pc = 0x1109d75c; continue;
 }
 0x1109d75c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1109d778; continue; }
  pc = 0x1109d768; continue;
 }
 0x1109d768 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109d768; continue; }
  pc = 0x1109d778; continue;
 }
 0x1109d778 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.ebp)), 0xfeu8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109d79b => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179cccu32; cpu.push(v); }
  cpu.push(0x1109d7ae); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109d7c4; continue;
 }
 0x1109d7b3 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11179cc8u32; cpu.push(v); }
  cpu.push(0x1109d7c1); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109d7c4; continue;
 }
 0x1109d7c4 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x1109d7cd); f_110022a0(cpu);
  pc = 0x1109d7cd; continue;
 }
 0x1109d7cd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.ebp)), 0xfeu8); cpu.w8(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109d7de => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d7e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d7e8); }
 let mut pc: u32 = 0x1109d7e8;
 loop { match pc {
 0x1109d7e8 => {
  { cpu.stos(1, false); }
  cpu.unimplemented(0x1109d7e9, "Aad");
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ecx); cpu.ebp = v; }
  { let at = cpu.ebx.wrapping_add(cpu.eax & 0xff); cpu.eax = (cpu.eax & 0xffffff00) | cpu.r8(at) as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x9b1109d6u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let at = cpu.ebx.wrapping_add(cpu.eax & 0xff); cpu.eax = (cpu.eax & 0xffffff00) | cpu.r8(at) as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = 0xd7u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  {  }
  {  }
  {  }
  {  }
  f_1109d800(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109d800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109d800); }
 let mut pc: u32 = 0x1109d800;
 loop { match pc {
 0x1109d800 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.edi)), 0x1u8); }
  if cpu.zf { pc = 0x1109da32; continue; }
  pc = 0x1109d812; continue;
 }
 0x1109d812 => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.edi)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x4u32); }
  { let v = cpu.esi; cpu.push(v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109da2b; continue; }
  pc = 0x1109d823; continue;
 }
 0x1109d823 => {
  pc = cpu.r32(0x1109da88u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1109d82a => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179cd0u32; cpu.push(v); }
  cpu.push(0x1109d84f); f_110de100(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.ebp = v; }
  if cpu.zf { pc = 0x1109d930; continue; }
  pc = 0x1109d85f; continue;
 }
 0x1109d85f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109d8af; continue; }
  pc = 0x1109d866; continue;
 }
 0x1109d866 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109d87e); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1109da2b; continue;
 }
 0x1109d8af => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1109da2b; continue; }
  pc = 0x1109d8b7; continue;
 }
 0x1109d8b7 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109d8be); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1109d901; continue; }
  pc = 0x1109d8c7; continue;
 }
 0x1109d8c7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109d901; continue; }
  pc = 0x1109d8d0; continue;
 }
 0x1109d8d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1109d8ed; continue; }
  pc = 0x1109d8dc; continue;
 }
 0x1109d8dc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109d8dc; continue; }
  pc = 0x1109d8ed; continue;
 }
 0x1109d8ed => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1109da2b; continue;
 }
 0x1109d901 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x1109d96a; continue;
 }
 0x1109d916 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1116b780u32; cpu.push(v); }
  cpu.push(0x1109d924); f_110de100(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.ebp = v; }
  if !cpu.zf { pc = 0x1109d952; continue; }
  pc = 0x1109d930; continue;
 }
 0x1109d930 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109d93b); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x1109da2b; continue;
 }
 0x1109d952 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109d9a2; continue; }
  pc = 0x1109d959; continue;
 }
 0x1109d959 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x1109d96a; continue;
 }
 0x1109d96a => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109d971); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1109da2b; continue;
 }
 0x1109d9a2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1109da2b; continue; }
  pc = 0x1109d9aa; continue;
 }
 0x1109d9aa => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109d9b1); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1109d901; continue; }
  pc = 0x1109d9be; continue;
 }
 0x1109d9be => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109d901; continue; }
  pc = 0x1109d9cb; continue;
 }
 0x1109d9cb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1109d9e8; continue; }
  pc = 0x1109d9d7; continue;
 }
 0x1109d9d7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109d9d7; continue; }
  pc = 0x1109d9e8; continue;
 }
 0x1109d9e8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1109da2b; continue;
 }
 0x1109d9f9 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179cccu32; cpu.push(v); }
  cpu.push(0x1109da0c); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109da22; continue;
 }
 0x1109da11 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11179cc8u32; cpu.push(v); }
  cpu.push(0x1109da1f); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109da22; continue;
 }
 0x1109da22 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  cpu.push(0x1109da2b); f_110022a0(cpu);
  pc = 0x1109da2b; continue;
 }
 0x1109da2b => {
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.edi)) & 0xfeu8; cpu.w8(0xau32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1109da32; continue;
 }
 0x1109da32 => {
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.edi)), 0x6u16); }
  if !cpu.zf { pc = 0x1109da7b; continue; }
  pc = 0x1109da39; continue;
 }
 0x1109da39 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109da49); f_110e7b20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109da59; continue; }
  pc = 0x1109da4d; continue;
 }
 0x1109da4d => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1109da54); f_110f81e0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109da59 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11179cdcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109da6e); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109da7b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109da88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109da88); }
 let mut pc: u32 = 0x1109da88;
 loop { match pc {
 0x1109da88 => {
  { let v: u8 = (cpu.ebx as u8).wrapping_sub((cpu.eax as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.push(0x2b); }
  cpu.call(0x1109da91); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109daa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109daa0); }
 let mut pc: u32 = 0x1109daa0;
 loop { match pc {
 0x1109daa0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x1109dacf; continue; }
  pc = 0x1109daaa; continue;
 }
 0x1109daaa => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109dacb; continue; }
  pc = 0x1109dab3; continue;
 }
 0x1109dab3 => {
  pc = cpu.r32(0x1109db74u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1109daba => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dac5); f_1113a013(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dacb; continue;
 }
 0x1109dacb => {
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0xfbu8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dacf; continue;
 }
 0x1109dacf => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dad7 => {
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0xfbu8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109daea => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  cpu.push(0x1109daf2); f_11139dc4(cpu);
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0xfbu8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dafe => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109db0e); f_110e7b20(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1109db54; continue; }
  pc = 0x1109db14; continue;
 }
 0x1109db14 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1109db1b); f_110f81e0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109db21); f_1108a440(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109db48; continue; }
  pc = 0x1109db28; continue;
 }
 0x1109db28 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  cpu.push(0x1109db34); f_110f81e0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11179cf8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109db45); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x1109db48; continue;
 }
 0x1109db48 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1109db4f); f_110f82f0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109db54 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11179cdcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109db69); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109db74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109db74); }
 let mut pc: u32 = 0x1109db74;
 loop { match pc {
 0x1109db74 => {
  { let v: u32 = 0xd71109dau32; cpu.edx = v; }
  { let v = cpu.st(0) * (cpu.r32(0x0u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.set_st(0, v); }
  { let v: u32 = cpu.adc32(cpu.ebx, cpu.ecx); cpu.ebx = v; }
  { let v = cpu.st(0) * (cpu.r32(0x0u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.set_st(0, v); }
  { let v: u32 = cpu.adc32(cpu.ebx, cpu.ecx); cpu.ebx = v; }
  { let v = cpu.st(0) * (cpu.r32(0x0u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.set_st(0, v); }
  { let v: u32 = cpu.adc32(cpu.edx, cpu.ebp); cpu.edx = v; }
  { let v = cpu.st(0) * (cpu.r32(0x0u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.set_st(0, v); }
  { let v: u32 = cpu.adc32(cpu.ebx, cpu.ecx); cpu.ebx = v; }
  { let v = cpu.st(0) * (cpu.r32(0x0u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.set_st(0, v); }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.edi); cpu.esi = v; }
  { let v = cpu.st(0) * (cpu.r32(0x0u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.set_st(0, v); }
  { let v: u32 = cpu.adc32(cpu.r32(0xffffff8bu32.wrapping_add(cpu.esi)), cpu.edx); cpu.w32(0xffffff8bu32.wrapping_add(cpu.esi), v); }
  cpu.unimplemented(0x1109db92, "Int1");
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0x8u8); }
  if cpu.zf { pc = 0x1109dbbf; continue; }
  pc = 0x1109db9a; continue;
 }
 0x1109db9a => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109dbbb; continue; }
  pc = 0x1109dba3; continue;
 }
 0x1109dba3 => {
  pc = cpu.r32(0x1109dc68u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1109dbaa => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dbb5); f_1113a01e(cpu);
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109dbbb; continue;
 }
 0x1109dbbb => {
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0xf7u8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dbbf; continue;
 }
 0x1109dbbf => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dbc7 => {
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0xf7u8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dbda => {
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0xf7u8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dbec => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dbfc); f_110e7b20(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1109dc42; continue; }
  pc = 0x1109dc02; continue;
 }
 0x1109dc02 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1109dc09); f_110f81e0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dc0f); f_1108a440(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109dc36; continue; }
  pc = 0x1109dc16; continue;
 }
 0x1109dc16 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  cpu.push(0x1109dc22); f_110f81e0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11179cf8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dc33); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x1109dc36; continue;
 }
 0x1109dc36 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1109dc3d); f_110f8340(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dc42 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11179cdcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dc57); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109db90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109db90); }
 let mut pc: u32 = 0x1109db90;
 loop { match pc {
 0x1109db90 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0x8u8); }
  if cpu.zf { pc = 0x1109dbbf; continue; }
  pc = 0x1109db9a; continue;
 }
 0x1109db9a => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109dbbb; continue; }
  pc = 0x1109dba3; continue;
 }
 0x1109dba3 => {
  pc = cpu.r32(0x1109dc68u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1109dbaa => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dbb5); f_1113a01e(cpu);
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109dbbb; continue;
 }
 0x1109dbbb => {
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0xf7u8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dbbf; continue;
 }
 0x1109dbbf => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dbc7 => {
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0xf7u8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dbda => {
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v: u8 = cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0xf7u8); cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dbec => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dbfc); f_110e7b20(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1109dc42; continue; }
  pc = 0x1109dc02; continue;
 }
 0x1109dc02 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1109dc09); f_110f81e0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dc0f); f_1108a440(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109dc36; continue; }
  pc = 0x1109dc16; continue;
 }
 0x1109dc16 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  cpu.push(0x1109dc22); f_110f81e0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11179cf8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dc33); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x1109dc36; continue;
 }
 0x1109dc36 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1109dc3d); f_110f8340(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dc42 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11179cdcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109dc57); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109dc68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109dc68); }
 let mut pc: u32 = 0x1109dc68;
 loop { match pc {
 0x1109dc68 => {
  { cpu.stos(1, false); }
  cpu.unimplemented(0x1109dc69, "Fisttp");
  { let v: u32 = cpu.adc32(cpu.edi, cpu.eax); cpu.edi = v; }
  cpu.unimplemented(0x1109dc6d, "Fisttp");
  { let v: u32 = cpu.adc32(cpu.r32(0xda1109dbu32.wrapping_add(cpu.ebx)), cpu.edi); cpu.w32(0xda1109dbu32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x1109dc75, "Fisttp");
  { let v: u32 = cpu.adc32(cpu.r32(0xda1109dbu32.wrapping_add(cpu.ebx)), cpu.edi); cpu.w32(0xda1109dbu32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x1109dc7d, "Fisttp");
  { let v: u32 = cpu.adc32(cpu.esp, cpu.ebp); cpu.esp = v; }
  cpu.unimplemented(0x1109dc81, "Fisttp");
  { let v: u32 = cpu.adc32(cpu.r32(0x90909090u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x90909090u32.wrapping_add(cpu.eax), v); }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_1109dc90(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109dc90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109dc90); }
 let mut pc: u32 = 0x1109dc90;
 loop { match pc {
 0x1109dc90 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0x2u8); }
  if cpu.zf { pc = 0x1109dd47; continue; }
  pc = 0x1109dca1; continue;
 }
 0x1109dca1 => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109dd43; continue; }
  pc = 0x1109dcae; continue;
 }
 0x1109dcae => {
  pc = cpu.r32(0x1109df0cu32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1109dcb5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x28u8); }
  if !cpu.zf { pc = 0x1109dd0c; continue; }
  pc = 0x1109dcc1; continue;
 }
 0x1109dcc1 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  if cpu.zf { pc = 0x1109dcee; continue; }
  pc = 0x1109dccd; continue;
 }
 0x1109dccd => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1109dce1); f_11139d8d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x1109dcec); f_1100ba10(cpu);
  pc = 0x1109dd43; continue;
 }
 0x1109dcee => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1109dd0a); f_1100ba10(cpu);
  pc = 0x1109dd43; continue;
 }
 0x1109dd0c => {
  { cpu.sub8((cpu.ecx as u8), 0x24u8); }
  if !cpu.zf { pc = 0x1109dd8d; continue; }
  pc = 0x1109dd11; continue;
 }
 0x1109dd11 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1109dd1a); f_11089fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109dd68; continue; }
  pc = 0x1109dd21; continue;
 }
 0x1109dd21 => {
  { let v: u32 = cpu.eax.wrapping_add(0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dd40; continue;
 }
 0x1109dd40 => {
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dd43; continue;
 }
 0x1109dd43 => {
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.esi)) & 0xfdu8; cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dd47; continue;
 }
 0x1109dd47 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x10u32); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1109dd68 => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dd40; continue;
 }
 0x1109dd8d => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  if cpu.zf { pc = 0x1109ddb7; continue; }
  pc = 0x1109dd96; continue;
 }
 0x1109dd96 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109ddaa); f_11139d8d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x1109ddb5); f_1100ba10(cpu);
  pc = 0x1109dd43; continue;
 }
 0x1109ddb7 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x1109ddd3); f_1100ba10(cpu);
  pc = 0x1109dd43; continue;
 }
 0x1109ddd8 => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dd43; continue;
 }
 0x1109de03 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1109de12; continue; }
  pc = 0x1109de0a; continue;
 }
 0x1109de0a => {
  { cpu.sub32(cpu.edi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1109de23; continue; }
  pc = 0x1109de12; continue;
 }
 0x1109de12 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109de20); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109de23; continue;
 }
 0x1109de23 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109de63; continue; }
  pc = 0x1109de3f; continue;
 }
 0x1109de3f => {
  { let v: u32 = cpu.eax.wrapping_add(0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dd40; continue;
 }
 0x1109de63 => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  pc = 0x1109dd40; continue;
 }
 0x1109de8b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109de9b); f_110e7b20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109dedf; continue; }
  pc = 0x1109de9f; continue;
 }
 0x1109de9f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179cdcu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1109deb4); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1109dedf => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1109deeb); f_110f8420(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109df0c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109df0c); }
 let mut pc: u32 = 0x1109df0c;
 loop { match pc {
 0x1109df0c => {
  { let v: u8 = 0xdcu8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.unimplemented(0x1109df11, "Fisttp");
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffddu32.wrapping_add(cpu.ebx)), cpu.eax); cpu.w32(0xffffffddu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_1109df30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109df30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109df30); }
 let mut pc: u32 = 0x1109df30;
 loop { match pc {
 0x1109df30 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and8(cpu.r8(0xau32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x1109df5d; continue; }
  pc = 0x1109df3f; continue;
 }
 0x1109df3f => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x6u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109df59; continue; }
  pc = 0x1109df4b; continue;
 }
 0x1109df4b => {
  pc = cpu.r32(0x1109e12cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1109df52 => {
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1109df59; continue;
 }
 0x1109df59 => {
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.esi)) & 0xfbu8; cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  pc = 0x1109df5d; continue;
 }
 0x1109df5d => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1109e115; continue; }
  pc = 0x1109df68; continue;
 }
 0x1109df68 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111a53ccu32)); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1109e115; continue; }
  pc = 0x1109df74; continue;
 }
 0x1109df74 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1109df80; continue; }
  pc = 0x1109df78; continue;
 }
 0x1109df78 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1109df91; continue; }
  pc = 0x1109df80; continue;
 }
 0x1109df80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109df8e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109df91; continue;
 }
 0x1109df91 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109dfaf => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  cpu.push(0x1109dfb7); f_11139dc4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1109df59; continue;
 }
 0x1109dfbc => {
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1109dfe7; continue; }
  pc = 0x1109dfc6; continue;
 }
 0x1109dfc6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xcu32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x1109e01d; continue; }
  pc = 0x1109dfd1; continue;
 }
 0x1109dfd1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1109dfd9); f_11089fd0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1109df59; continue;
 }
 0x1109dfe7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  cpu.push(0x1109dff2); f_110e7b20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109e016; continue; }
  pc = 0x1109dff6; continue;
 }
 0x1109dff6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11179cdcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109e00b); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109e016 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1109e01d); f_110f81e0(cpu);
  pc = 0x1109e01d; continue;
 }
 0x1109e01d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x24u8); }
  if !cpu.zf { pc = 0x1109e052; continue; }
  pc = 0x1109e024; continue;
 }
 0x1109e024 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1109e02f); f_11089fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109e04d; continue; }
  pc = 0x1109e036; continue;
 }
 0x1109e036 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x11179dacu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109e042); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109e04d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  pc = 0x1109e0c0; continue;
 }
 0x1109e052 => {
  { cpu.sub8((cpu.ecx as u8), 0x2au8); }
  if cpu.zf { pc = 0x1109e08f; continue; }
  pc = 0x1109e057; continue;
 }
 0x1109e057 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx & 0xcu32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x1109e079; continue; }
  pc = 0x1109e063; continue;
 }
 0x1109e063 => {
  { let v = 0x11179dacu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109e06e); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109e079 => {
  { let v = 0x11179d74u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109e084); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109e08f => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e098); f_1108a440(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1109e0b6; continue; }
  pc = 0x1109e0a0; continue;
 }
 0x1109e0a0 => {
  { let v = 0x11179d48u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109e0ab); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109e0b6 => {
  cpu.push(0x1109e0bb); f_1113a013(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1109e0c0; continue;
 }
 0x1109e0c0 => {
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.esi)), 0x0u16); }
  if !cpu.zf { pc = 0x1109e0cf; continue; }
  pc = 0x1109e0c7; continue;
 }
 0x1109e0c7 => {
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x1109df59; continue;
 }
 0x1109e0cf => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1109e112; continue; }
  pc = 0x1109e0d3; continue;
 }
 0x1109e0d3 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x111a53ccu32)); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1109e112; continue; }
  pc = 0x1109e0db; continue;
 }
 0x1109e0db => {
  { cpu.sub32(cpu.edi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1109e0f4; continue; }
  pc = 0x1109e0e3; continue;
 }
 0x1109e0e3 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109e0f1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109e0f4; continue;
 }
 0x1109e0f4 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109e112 => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1109e116; continue;
 }
 0x1109e115 => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x1109e116; continue;
 }
 0x1109e116 => {
  { let v = 0x11179d24u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109e121); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e12c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e12c); }
 let mut pc: u32 = 0x1109e12c;
 loop { match pc {
 0x1109e12c => {
  { let v: u32 = 0x521109dfu32; cpu.esp = v; }
  cpu.unimplemented(0x1109e131, "Fisttp");
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffdfu32.wrapping_add(cpu.ecx)), cpu.ebx); cpu.w32(0xffffffdfu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.unimplemented(0x1109e139, "Fisttp");
  { let v: u32 = cpu.adc32(cpu.r32(0x591109dfu32.wrapping_add(cpu.edi)), cpu.ebp); cpu.w32(0x591109dfu32.wrapping_add(cpu.edi), v); }
  cpu.unimplemented(0x1109e141, "Fisttp");
  { let v: u32 = cpu.adc32(cpu.r32(0x90901109u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(8))), cpu.edi); cpu.w32(0x90901109u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(8)), v); }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_1109e150(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e150); }
 let mut pc: u32 = 0x1109e150;
 loop { match pc {
 0x1109e150 => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ecx)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1109e189; continue; }
  pc = 0x1109e159; continue;
 }
 0x1109e159 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1109e181; continue; }
  pc = 0x1109e15c; continue;
 }
 0x1109e15c => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1109e19b; continue; }
  pc = 0x1109e161; continue;
 }
 0x1109e161 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109e171); f_110e7b20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109e19b; continue; }
  pc = 0x1109e175; continue;
 }
 0x1109e175 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1109e17c); f_110f81e0(cpu);
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x28u8); }
  if !cpu.zf { pc = 0x1109e19b; continue; }
  pc = 0x1109e181; continue;
 }
 0x1109e181 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109e189 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x28u8); }
  if !cpu.zf { pc = 0x1109e19b; continue; }
  pc = 0x1109e193; continue;
 }
 0x1109e193 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1109e19b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e1a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e1a0); }
 let mut pc: u32 = 0x1109e1a0;
 loop { match pc {
 0x1109e1a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x108u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1109e1d5; continue; }
  pc = 0x1109e1ba; continue;
 }
 0x1109e1ba => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1109e1c4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x1109e26a; continue;
 }
 0x1109e1d5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109e226; continue; }
  pc = 0x1109e1db; continue;
 }
 0x1109e1db => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1109e26a; continue; }
  pc = 0x1109e1e3; continue;
 }
 0x1109e1e3 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1109e1ea); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1109e226; continue; }
  pc = 0x1109e1f2; continue;
 }
 0x1109e1f2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109e226; continue; }
  pc = 0x1109e1fb; continue;
 }
 0x1109e1fb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1109e217; continue; }
  pc = 0x1109e207; continue;
 }
 0x1109e207 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109e207; continue; }
  pc = 0x1109e217; continue;
 }
 0x1109e217 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x1109e26a; continue;
 }
 0x1109e226 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1109e240); f_11116d20(cpu);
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1109e26a; continue;
 }
 0x1109e26a => {
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1109e27a); f_1113a71f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109e28a; continue; }
  pc = 0x1109e281; continue;
 }
 0x1109e281 => {
  { let v: u32 = 0x1u32; cpu.w32(0x40u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1109e291; continue;
 }
 0x1109e28a => {
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1109e291; continue;
 }
 0x1109e291 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x1010101u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x1010101u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109e411; continue; }
  pc = 0x1109e2dd; continue;
 }
 0x1109e2dd => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1109e411; continue; }
  pc = 0x1109e2e6; continue;
 }
 0x1109e2e6 => {
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109e2ea; continue;
 }
 0x1109e2ea => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x5bu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1109e2f6); f_1113a540(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1109e411; continue; }
  pc = 0x1109e303; continue;
 }
 0x1109e303 => {
  { let v = 0x5du32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e30b); f_1113a540(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109e3f7; continue; }
  pc = 0x1109e316; continue;
 }
 0x1109e316 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edi); cpu.ebx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109e32b); f_1113a430(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x2cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x0u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  cpu.push(0x1109e33c); f_1113a540(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x1109e365; continue; }
  pc = 0x1109e347; continue;
 }
 0x1109e347 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.sar32(cpu.ebx, 1u32); cpu.ebx = v; }
  cpu.push(0x1109e355); f_1113a01e(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  pc = 0x1109e2ea; continue;
 }
 0x1109e365 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if !cpu.zf { pc = 0x1109e38d; continue; }
  pc = 0x1109e36d; continue;
 }
 0x1109e36d => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.sar32(cpu.ebx, 1u32); cpu.ebx = v; }
  cpu.push(0x1109e37c); f_1113a01e(cpu);
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x34u32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1109e2ea; continue;
 }
 0x1109e38d => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.sbb32(cpu.edi, cpu.edi); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109e3bf); f_1113a01e(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(4)), v); cpu.fpop(); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  if cpu.zf { pc = 0x1109e3f1; continue; }
  pc = 0x1109e3d7; continue;
 }
 0x1109e3d7 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 1u32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109e3e2); f_1113a01e(cpu);
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.ebp).wrapping_add(cpu.edi.wrapping_mul(4)), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.ebp).wrapping_add(cpu.edi.wrapping_mul(4)), v); }
  pc = 0x1109e3f1; continue;
 }
 0x1109e3f1 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1109e2ea; continue;
 }
 0x1109e3f7 => {
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179dd8u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x1109e40e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109e411; continue;
 }
 0x1109e411 => {
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1109e421); f_1113a797(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0xffffff9eu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109e4a6; continue; }
  pc = 0x1109e42c; continue;
 }
 0x1109e42c => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x1109e4d0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x1109e4b4u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x1109e43b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x108u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x1109e44f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x108u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x1109e463 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x108u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x1109e477 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x108u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x1109e48b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x108u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x1109e49f => {
  { let v: u32 = 0x2u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1109e4a6; continue;
 }
 0x1109e4a6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x108u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e4b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e4b4); }
 let mut pc: u32 = 0x1109e4b4;
 loop { match pc {
 0x1109e4b4 => {
  { let v = cpu.flags() & 0xff; cpu.eax = (cpu.eax & 0xffff00ff) | (v << 8); }
  cpu.unimplemented(0x1109e4b5, "In");
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x1109e4b9, "In");
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.edi)), cpu.esi); cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x1109e4c0, "Arpl");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  cpu.unimplemented(0x1109e4c9, "In");
  { let v: u32 = cpu.adc32(cpu.r32(0x1109e4u32.wrapping_add(cpu.esi)), cpu.esp); cpu.w32(0x1109e4u32.wrapping_add(cpu.esi), v); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.add32(cpu.eax, 0x90909090u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_1109e4f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e4d0); }
 let mut pc: u32 = 0x1109e4d0;
 loop { match pc {
 0x1109e4d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { cpu.push(0x2b); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.add32(cpu.eax, 0x90909090u32); cpu.eax = v; }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_1109e4f0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e4f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e4f0); }
 let mut pc: u32 = 0x1109e4f0;
 loop { match pc {
 0x1109e4f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp & 0xfffffff8u32; cpu.esp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  if cpu.zf { pc = 0x1109e528; continue; }
  pc = 0x1109e513; continue;
 }
 0x1109e513 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1109e51f; continue; }
  pc = 0x1109e516; continue;
 }
 0x1109e516 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1109e52c; continue; }
  pc = 0x1109e51b; continue;
 }
 0x1109e51b => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1109e52c; continue;
 }
 0x1109e51f => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x1109e52c; continue;
 }
 0x1109e528 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109e52c; continue;
 }
 0x1109e52c => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109e658; continue; }
  pc = 0x1109e534; continue;
 }
 0x1109e534 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109e53e; continue;
 }
 0x1109e53e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  if cpu.zf { pc = 0x1109e582; continue; }
  pc = 0x1109e549; continue;
 }
 0x1109e549 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109e646; continue; }
  pc = 0x1109e551; continue;
 }
 0x1109e551 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1109e570; continue; }
  pc = 0x1109e555; continue;
 }
 0x1109e555 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  cpu.push(0x1109e55c); f_11139dc4(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179e98u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e568); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109e646; continue;
 }
 0x1109e570 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179e90u32; cpu.push(v); }
  pc = 0x1109e63d; continue;
 }
 0x1109e582 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109e60b; continue; }
  pc = 0x1109e58a; continue;
 }
 0x1109e58a => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1109e5d1; continue; }
  pc = 0x1109e591; continue;
 }
 0x1109e591 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1109e5b0; continue; }
  pc = 0x1109e595; continue;
 }
 0x1109e595 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  cpu.push(0x1109e59d); f_11139dc4(cpu);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109e5a5); f_11139dc4(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179e84u32; cpu.push(v); }
  pc = 0x1109e63d; continue;
 }
 0x1109e5b0 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179e74u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e5cc); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x1109e646; continue;
 }
 0x1109e5d1 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109e60b; continue; }
  pc = 0x1109e5d5; continue;
 }
 0x1109e5d5 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1109e607; continue; }
  pc = 0x1109e5dc; continue;
 }
 0x1109e5dc => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1109e5f8; continue; }
  pc = 0x1109e5e0; continue;
 }
 0x1109e5e0 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  cpu.push(0x1109e5e7); f_11139dc4(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179e60u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e5f3); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109e646; continue;
 }
 0x1109e5f8 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179e4cu32; cpu.push(v); }
  pc = 0x1109e63d; continue;
 }
 0x1109e607 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109e646; continue; }
  pc = 0x1109e60b; continue;
 }
 0x1109e60b => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109e646; continue; }
  pc = 0x1109e612; continue;
 }
 0x1109e612 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1109e62f; continue; }
  pc = 0x1109e616; continue;
 }
 0x1109e616 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  cpu.push(0x1109e61e); f_11139dc4(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179e38u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e62a); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109e646; continue;
 }
 0x1109e62f => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179e24u32; cpu.push(v); }
  pc = 0x1109e63d; continue;
 }
 0x1109e63d => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e643); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1109e646; continue;
 }
 0x1109e646 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esi, 0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1109e53e; continue; }
  pc = 0x1109e658; continue;
 }
 0x1109e658 => {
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
pub fn f_1109e670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e670); }
 let mut pc: u32 = 0x1109e670;
 loop { match pc {
 0x1109e670 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109e68d; continue; }
  pc = 0x1109e67f; continue;
 }
 0x1109e67f => {
  { let v = 0x11179edcu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e68a); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109e68d; continue;
 }
 0x1109e68d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109e6cd; continue; }
  pc = 0x1109e695; continue;
 }
 0x1109e695 => {
  pc = cpu.r32(0x1109e704u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1109e69c => {
  { let v = 0x11179ed4u32; cpu.push(v); }
  pc = 0x1109e6c4; continue;
 }
 0x1109e6a3 => {
  { let v = 0x11179eccu32; cpu.push(v); }
  pc = 0x1109e6c4; continue;
 }
 0x1109e6aa => {
  { let v = 0x11179ec0u32; cpu.push(v); }
  pc = 0x1109e6c4; continue;
 }
 0x1109e6b1 => {
  { let v = 0x11179eb8u32; cpu.push(v); }
  pc = 0x1109e6c4; continue;
 }
 0x1109e6b8 => {
  { let v = 0x11179eb0u32; cpu.push(v); }
  pc = 0x1109e6c4; continue;
 }
 0x1109e6bf => {
  { let v = 0x11179ea4u32; cpu.push(v); }
  pc = 0x1109e6c4; continue;
 }
 0x1109e6c4 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e6ca); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109e6cd; continue;
 }
 0x1109e6cd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x111778fcu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e6de); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e6e9); f_1109e4f0(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109e6fe; continue; }
  pc = 0x1109e6f0; continue;
 }
 0x1109e6f0 => {
  { let v = 0x11179ea0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109e6fb); f_1109d210(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1109e6fe; continue;
 }
 0x1109e6fe => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e704(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e704); }
 let mut pc: u32 = 0x1109e704;
 loop { match pc {
 0x1109e704 => {
  { let v: u32 = 0xa31109e6u32; cpu.eax = v; }
  cpu.unimplemented(0x1109e709, "Out");
  { let v: u32 = cpu.adc32(cpu.r32(0xaa1109e6u32.wrapping_add(cpu.edi)), cpu.edi); cpu.w32(0xaa1109e6u32.wrapping_add(cpu.edi), v); }
  cpu.unimplemented(0x1109e711, "Out");
  { let v: u32 = cpu.adc32(cpu.r32(0x9c1109e6u32.wrapping_add(cpu.ecx)), cpu.esi); cpu.w32(0x9c1109e6u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x1109e719, "Out");
  { let v: u32 = cpu.adc32(cpu.r32(0xe8909090u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0xe8909090u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax | cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1109e760; continue;
 }
 0x1109e760 => {
  { let v = 0x1109e770u32; cpu.push(v); }
  cpu.push(0x1109e76a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e720); }
 let mut pc: u32 = 0x1109e720;
 loop { match pc {
 0x1109e720 => {
  cpu.push(0x1109e725); f_1109e730(cpu);
  pc = 0x1109e760; continue;
 }
 0x1109e760 => {
  { let v = 0x1109e770u32; cpu.push(v); }
  cpu.push(0x1109e76a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e730); }
 let mut pc: u32 = 0x1109e730;
 loop { match pc {
 0x1109e730 => {
  { let v = 0x50u32; cpu.push(v); }
  { let v = 0x1109e790u32; cpu.push(v); }
  { let v = 0x111a88b0u32; cpu.push(v); }
  { let v = 0x1116ee5cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11179ee0u32; cpu.push(v); }
  { let v: u32 = 0x111a8720u32; cpu.ecx = v; }
  cpu.push(0x1109e752); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e770); }
 let mut pc: u32 = 0x1109e770;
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
 0x1109e770 => {
  { let v: u8 = cpu.r8(0x111a8620u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109e78e; continue; }
  pc = 0x1109e77c; continue;
 }
 0x1109e77c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8620u32, v); }
  { let v: u32 = 0x111a8720u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x1109e78e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e790); }
 let mut pc: u32 = 0x1109e790;
 loop { match pc {
 0x1109e790 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c1ebu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1109e7ad); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1109e7d6; continue; }
  pc = 0x1109e7c0; continue;
 }
 0x1109e7c0 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1109e7c7); f_110a0190(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1109e7d6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e7f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e7f0); }
 let mut pc: u32 = 0x1109e7f0;
 loop { match pc {
 0x1109e7f0 => {
  { let v: u32 = 0x111a8720u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e800); }
 let mut pc: u32 = 0x1109e800;
 loop { match pc {
 0x1109e800 => {
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1109e819; continue; }
  pc = 0x1109e80d; continue;
 }
 0x1109e80d => {
  { cpu.sub32(cpu.r32(0x4cu32.wrapping_add(cpu.ecx)), cpu.ecx); }
  if !cpu.zf { pc = 0x1109e819; continue; }
  pc = 0x1109e812; continue;
 }
 0x1109e812 => {
  cpu.push(0x1109e817); f_1109e880(cpu);
  pc = 0x1109e83e; continue;
 }
 0x1109e819 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x111a8894u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x111a8894u32, v); }
  pc = 0x1109e83e; continue;
 }
 0x1109e83e => {
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x111a8210u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e880); }
 let mut pc: u32 = 0x1109e880;
 loop { match pc {
 0x1109e880 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1109e887); f_11139d50(cpu);
  { let v: u32 = cpu.r32(0x111a8884u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x50u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x111a8884u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e8a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e8a0); }
 let mut pc: u32 = 0x1109e8a0;
 loop { match pc {
 0x1109e8a0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1109e8ac); f_11065ca0(cpu);
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x111a8894u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x111a8894u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e900); }
 let mut pc: u32 = 0x1109e900;
 loop { match pc {
 0x1109e900 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111a8890u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111a8894u32, v); }
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.eax = v; }
  { let v: u32 = 0x1194u32; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  pc = 0x1109e942; continue;
 }
 0x1109e942 => {
  cpu.push(0x1109e947); f_1109e880(cpu);
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x111a8894u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x111a8894u32, v); }
  if !cpu.zf { pc = 0x1109e942; continue; }
  pc = 0x1109e981; continue;
 }
 0x1109e981 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109e990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109e990); }
 let mut pc: u32 = 0x1109e990;
 loop { match pc {
 0x1109e990 => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x1109e9b6; continue; }
  pc = 0x1109e99d; continue;
 }
 0x1109e99d => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1109e9b0; continue; }
  pc = 0x1109e9a4; continue;
 }
 0x1109e9a4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x1109e9ab); cpu.call(t);
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  pc = 0x1109e9b0; continue;
 }
 0x1109e9b0 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  if !cpu.zf { pc = 0x1109e99d; continue; }
  pc = 0x1109e9b6; continue;
 }
 0x1109e9b6 => {
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x1109e9db; continue; }
  pc = 0x1109e9c2; continue;
 }
 0x1109e9c2 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1109e9d5; continue; }
  pc = 0x1109e9c9; continue;
 }
 0x1109e9c9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x1109e9d0); cpu.call(t);
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  pc = 0x1109e9d5; continue;
 }
 0x1109e9d5 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  if !cpu.zf { pc = 0x1109e9c2; continue; }
  pc = 0x1109e9db; continue;
 }
 0x1109e9db => {
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x1109e9fe; continue; }
  pc = 0x1109e9e7; continue;
 }
 0x1109e9e7 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1109e9f0); f_1109ea40(cpu);
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  if !cpu.zf { pc = 0x1109e9e7; continue; }
  pc = 0x1109e9fe; continue;
 }
 0x1109e9fe => {
  { let v: u32 = 0x0u32; cpu.w32(0x111a8890u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x111a8894u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c28u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109ea40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ea40); }
 let mut pc: u32 = 0x1109ea40;
 loop { match pc {
 0x1109ea40 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109ea4a); f_111398cf(cpu);
  { let v: u32 = cpu.r32(0x111a8884u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x50u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x111a8884u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109ea60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ea60); }
 let mut pc: u32 = 0x1109ea60;
 loop { match pc {
 0x1109ea60 => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109ea6e; continue; }
  pc = 0x1109ea69; continue;
 }
 0x1109ea69 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1109ea6e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109ea80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ea80); }
 let mut pc: u32 = 0x1109ea80;
 loop { match pc {
 0x1109ea80 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ea9e; continue; }
  pc = 0x1109ea99; continue;
 }
 0x1109ea99 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109eaae; continue; }
  pc = 0x1109ea9e; continue;
 }
 0x1109ea9e => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109eaab); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109eaae; continue;
 }
 0x1109eaae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109eac7; continue; }
  pc = 0x1109eac2; continue;
 }
 0x1109eac2 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ead7; continue; }
  pc = 0x1109eac7; continue;
 }
 0x1109eac7 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109ead4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109ead7; continue;
 }
 0x1109ead7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109eae8); f_11144cc0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109eaf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109eaf0); }
 let mut pc: u32 = 0x1109eaf0;
 loop { match pc {
 0x1109eaf0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x111a88a8u32, v); }
  if cpu.zf { pc = 0x1109eb4b; continue; }
  pc = 0x1109eb05; continue;
 }
 0x1109eb05 => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109eb4b; continue; }
  pc = 0x1109eb0e; continue;
 }
 0x1109eb0e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1109eb2a; continue; }
  pc = 0x1109eb1a; continue;
 }
 0x1109eb1a => {
  { let v = 0x1116e2c8u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109eb27); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109eb2a; continue;
 }
 0x1109eb2a => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1109eb37; continue; }
  pc = 0x1109eb30; continue;
 }
 0x1109eb30 => {
  { let v: u32 = 0x1u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1109eb37; continue;
 }
 0x1109eb37 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1109ea80u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109eb47); f_1113a8d1(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1109eb4b; continue;
 }
 0x1109eb4b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109eb50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109eb50); }
 let mut pc: u32 = 0x1109eb50;
 loop { match pc {
 0x1109eb50 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109eb65; continue; }
  pc = 0x1109eb60; continue;
 }
 0x1109eb60 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109eb7e; continue; }
  pc = 0x1109eb65; continue;
 }
 0x1109eb65 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109eb72); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1109eb7e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109eb90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109eb90); }
 let mut pc: u32 = 0x1109eb90;
 loop { match pc {
 0x1109eb90 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1109ecd9; continue; }
  pc = 0x1109eba9; continue;
 }
 0x1109eba9 => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109ecd9; continue; }
  pc = 0x1109ebb6; continue;
 }
 0x1109ebb6 => {
  { let v: u32 = cpu.r32(0x111a88a8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109ebc4; continue; }
  pc = 0x1109ebbf; continue;
 }
 0x1109ebbf => {
  cpu.push(0x1109ebc4); f_1109eaf0(cpu);
  pc = 0x1109ebc4; continue;
 }
 0x1109ebc4 => {
  { let v: u32 = cpu.r32(0x111a8624u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x111a8888u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x111a87f4u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x111a8624u32, v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.ecx; cpu.w32(0x111a8888u32, v); }
  if cpu.zf { pc = 0x1109ec33; continue; }
  pc = 0x1109ebe8; continue;
 }
 0x1109ebe8 => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ebf5; continue; }
  pc = 0x1109ebf0; continue;
 }
 0x1109ebf0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ec05; continue; }
  pc = 0x1109ebf5; continue;
 }
 0x1109ebf5 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109ec02); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109ec05; continue;
 }
 0x1109ec05 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109ec16); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109ec33; continue; }
  pc = 0x1109ec1d; continue;
 }
 0x1109ec1d => {
  { let v: u32 = cpu.r32(0x111a86ccu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x111a86ccu32, v); }
  { let v: u32 = cpu.r32(0x111a87f4u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1109ec33 => {
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1109ecd9; continue; }
  pc = 0x1109ec4d; continue;
 }
 0x1109ec4d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 1u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ec65; continue; }
  pc = 0x1109ec60; continue;
 }
 0x1109ec60 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ec75; continue; }
  pc = 0x1109ec65; continue;
 }
 0x1109ec65 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109ec72); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109ec75; continue;
 }
 0x1109ec75 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ec8a; continue; }
  pc = 0x1109ec85; continue;
 }
 0x1109ec85 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ec9a; continue; }
  pc = 0x1109ec8a; continue;
 }
 0x1109ec8a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109ec97); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109ec9a; continue;
 }
 0x1109ec9a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1109ecaf); f_11144cc0(cpu);
  { let v: u32 = cpu.r32(0x111a8888u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0x111a8888u32, v); }
  if (cpu.sf == cpu.of) { pc = 0x1109ecc8; continue; }
  pc = 0x1109ecc3; continue;
 }
 0x1109ecc3 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.ebp = v; }
  pc = 0x1109eccf; continue;
 }
 0x1109ecc8 => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ece1; continue; }
  pc = 0x1109ecca; continue;
 }
 0x1109ecca => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109eccf; continue;
 }
 0x1109eccf => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x18u32.wrapping_add(cpu.esp))); }
  if (cpu.sf == cpu.of) { pc = 0x1109ec4d; continue; }
  pc = 0x1109ecd9; continue;
 }
 0x1109ecd9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1109ece1 => {
  { let v: u32 = cpu.edi; cpu.w32(0x111a87f4u32, v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109ecf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ecf0); }
 let mut pc: u32 = 0x1109ecf0;
 loop { match pc {
 0x1109ecf0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c210u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109ed1c); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109ed3a); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x1109ed9e; continue; }
  pc = 0x1109ed51; continue;
 }
 0x1109ed51 => {
  { let v = 0x11179f74u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x1109ed5c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u8 = 0x0u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1109ed75; continue; }
  pc = 0x1109ed6c; continue;
 }
 0x1109ed6c => {
  cpu.push(0x1109ed71); f_11006d80(cpu);
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109ed75; continue;
 }
 0x1109ed75 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x1109f0d8; continue; }
  pc = 0x1109ed89; continue;
 }
 0x1109ed89 => {
  cpu.push(0x1109ed8e); f_11006d80(cpu);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1109ed9e => {
  { cpu.sub32(cpu.r32(0x111a88a8u32), cpu.ebp); }
  if cpu.zf { pc = 0x1109edab; continue; }
  pc = 0x1109eda6; continue;
 }
 0x1109eda6 => {
  cpu.push(0x1109edab); f_1109eaf0(cpu);
  pc = 0x1109edab; continue;
 }
 0x1109edab => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if cpu.zf { pc = 0x1109edc7; continue; }
  pc = 0x1109edb9; continue;
 }
 0x1109edb9 => {
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109edc7; continue;
 }
 0x1109edc7 => {
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1109f07b; continue; }
  pc = 0x1109edef; continue;
 }
 0x1109edef => {
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x1109edf8; continue;
 }
 0x1109edf2 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x1109edf8; continue;
 }
 0x1109edf8 => {
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ee07; continue; }
  pc = 0x1109ee02; continue;
 }
 0x1109ee02 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ee17; continue; }
  pc = 0x1109ee07; continue;
 }
 0x1109ee07 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109ee14); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109ee17; continue;
 }
 0x1109ee17 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ee30; continue; }
  pc = 0x1109ee2b; continue;
 }
 0x1109ee2b => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ee40; continue; }
  pc = 0x1109ee30; continue;
 }
 0x1109ee30 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109ee3d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109ee40; continue;
 }
 0x1109ee40 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if !cpu.zf { pc = 0x1109ee6f; continue; }
  pc = 0x1109ee4e; continue;
 }
 0x1109ee4e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109ee5a); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x1109ef5b; continue;
 }
 0x1109ee6f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x1109eec2; continue; }
  pc = 0x1109ee77; continue;
 }
 0x1109ee77 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109ee93); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1109ef59; continue;
 }
 0x1109eec2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1109ef5b; continue; }
  pc = 0x1109eeca; continue;
 }
 0x1109eeca => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109eed3); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1109ef13; continue; }
  pc = 0x1109eedd; continue;
 }
 0x1109eedd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109ef13; continue; }
  pc = 0x1109eee6; continue;
 }
 0x1109eee6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1109ef04; continue; }
  pc = 0x1109eef2; continue;
 }
 0x1109eef2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109eef2; continue; }
  pc = 0x1109ef04; continue;
 }
 0x1109ef04 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1109ef5b; continue;
 }
 0x1109ef13 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1109ef2f); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1109ef59; continue;
 }
 0x1109ef59 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x1109ef5b; continue;
 }
 0x1109ef5b => {
  { let v: u32 = cpu.r32(0x111a889cu32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ef6a; continue; }
  pc = 0x1109ef65; continue;
 }
 0x1109ef65 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109ef7a; continue; }
  pc = 0x1109ef6a; continue;
 }
 0x1109ef6a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109ef77); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109ef7a; continue;
 }
 0x1109ef7a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ebx = v; }
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1109ef8e; continue; }
  pc = 0x1109ef85; continue;
 }
 0x1109ef85 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1109f05d; continue;
 }
 0x1109ef8e => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1109efb3; continue; }
  pc = 0x1109ef96; continue;
 }
 0x1109ef96 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109efa8); f_110de6f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109f05d; continue; }
  pc = 0x1109efb3; continue;
 }
 0x1109efb3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x11179f70u32; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109efca); f_110022a0(cpu);
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1109effa; continue; }
  pc = 0x1109efd1; continue;
 }
 0x1109efd1 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  cpu.push(0x1109efdf); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109eff2; continue; }
  pc = 0x1109efe7; continue;
 }
 0x1109efe7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109eff2; continue; }
  pc = 0x1109efee; continue;
 }
 0x1109efee => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1109eff7; continue;
 }
 0x1109eff2 => {
  { let v: u32 = 0x1118fd20u32; cpu.eax = v; }
  pc = 0x1109eff7; continue;
 }
 0x1109eff7 => {
  { let v: u8 = 0x2au8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1109effa; continue;
 }
 0x1109effa => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1109f02a; continue; }
  pc = 0x1109efff; continue;
 }
 0x1109efff => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  cpu.push(0x1109f00b); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f022; continue; }
  pc = 0x1109f013; continue;
 }
 0x1109f013 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1109f022; continue; }
  pc = 0x1109f017; continue;
 }
 0x1109f017 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x1109f022; continue; }
  pc = 0x1109f01c; continue;
 }
 0x1109f01c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x1109f027; continue;
 }
 0x1109f022 => {
  { let v: u32 = 0x1118fd20u32; cpu.eax = v; }
  pc = 0x1109f027; continue;
 }
 0x1109f027 => {
  { let v: u8 = 0x43u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1109f02a; continue;
 }
 0x1109f02a => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1109f03c; continue; }
  pc = 0x1109f02f; continue;
 }
 0x1109f02f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109f039); f_11002150(cpu);
  { let v: u8 = 0x25u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1109f03c; continue;
 }
 0x1109f03c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11179f64u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x1109f05a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1109f05d; continue;
 }
 0x1109f05d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109edf2; continue; }
  pc = 0x1109f072; continue;
 }
 0x1109f072 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1109f07b; continue;
 }
 0x1109f07b => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179f04u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x1109f08e); cpu.call(t);
  { let v: u32 = cpu.r32(0x111a53ecu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ecx)), cpu.ebp); }
  if cpu.zf { pc = 0x1109f0af; continue; }
  pc = 0x1109f09c; continue;
 }
 0x1109f09c => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x1109f0af; continue; }
  pc = 0x1109f0a0; continue;
 }
 0x1109f0a0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11179ee8u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x1109f0ac); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109f0af; continue;
 }
 0x1109f0af => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u8 = 0x0u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x1109f0c7; continue; }
  pc = 0x1109f0be; continue;
 }
 0x1109f0be => {
  cpu.push(0x1109f0c3); f_11006d80(cpu);
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109f0c7; continue;
 }
 0x1109f0c7 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109f0d8); f_11001840(cpu);
  pc = 0x1109f0d8; continue;
 }
 0x1109f0d8 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109f0f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109f0f0); }
 let mut pc: u32 = 0x1109f0f0;
 loop { match pc {
 0x1109f0f0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c230u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109f11f); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109f13e); f_11065e40(cpu);
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179fdcu32; cpu.push(v); }
  cpu.push(0x1109f156); f_110de100(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x1109f180; continue; }
  pc = 0x1109f15f; continue;
 }
 0x1109f15f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109f16b); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x1109f26e; continue;
 }
 0x1109f180 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x1109f1d3; continue; }
  pc = 0x1109f188; continue;
 }
 0x1109f188 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109f1a4); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1109f26a; continue;
 }
 0x1109f1d3 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1109f26e; continue; }
  pc = 0x1109f1db; continue;
 }
 0x1109f1db => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109f1e4); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1109f224; continue; }
  pc = 0x1109f1ee; continue;
 }
 0x1109f1ee => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109f224; continue; }
  pc = 0x1109f1f7; continue;
 }
 0x1109f1f7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1109f215; continue; }
  pc = 0x1109f203; continue;
 }
 0x1109f203 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109f203; continue; }
  pc = 0x1109f215; continue;
 }
 0x1109f215 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1109f26e; continue;
 }
 0x1109f224 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1109f240); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1109f26a; continue;
 }
 0x1109f26a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x1109f26e; continue;
 }
 0x1109f26e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x1109f275); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11195238u32; cpu.push(v); }
  cpu.push(0x1109f280); f_11065a20(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1109f2c3; continue; }
  pc = 0x1109f289; continue;
 }
 0x1109f289 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179fd4u32; cpu.push(v); }
  cpu.push(0x1109f297); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109f2a4); f_11001fb0(cpu);
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1109f333; continue; }
  pc = 0x1109f2b2; continue;
 }
 0x1109f2b2 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1109f333; continue; }
  pc = 0x1109f2b7; continue;
 }
 0x1109f2b7 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179fccu32; cpu.push(v); }
  pc = 0x1109f321; continue;
 }
 0x1109f2c3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x1109f2ca); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c4788u32; cpu.push(v); }
  cpu.push(0x1109f2d5); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1109f2fb; continue; }
  pc = 0x1109f2dc; continue;
 }
 0x1109f2dc => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109f2e3); f_110e4720(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109f2eb); f_11029750(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179fc0u32; cpu.push(v); }
  cpu.push(0x1109f2f6); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109f329; continue;
 }
 0x1109f2fb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1109f302); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c6920u32; cpu.push(v); }
  cpu.push(0x1109f30d); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1109f333; continue; }
  pc = 0x1109f314; continue;
 }
 0x1109f314 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109f31b); f_110f81d0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179fb8u32; cpu.push(v); }
  pc = 0x1109f321; continue;
 }
 0x1109f321 => {
  cpu.push(0x1109f326); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109f329; continue;
 }
 0x1109f329 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109f333); f_11001fb0(cpu);
  pc = 0x1109f333; continue;
 }
 0x1109f333 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1109f381; continue; }
  pc = 0x1109f33f; continue;
 }
 0x1109f33f => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1109f349; continue; }
  pc = 0x1109f342; continue;
 }
 0x1109f342 => {
  { let v = 0x11179facu32; cpu.push(v); }
  pc = 0x1109f386; continue;
 }
 0x1109f349 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1109f350); f_110a1850(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f37a; continue; }
  pc = 0x1109f354; continue;
 }
 0x1109f354 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 13u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1109f362); f_110a1850(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1109f369); f_110e8320(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179fa0u32; cpu.push(v); }
  cpu.push(0x1109f374); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x1109f386; continue;
 }
 0x1109f37a => {
  { let v = 0x11179f94u32; cpu.push(v); }
  pc = 0x1109f386; continue;
 }
 0x1109f381 => {
  { let v = 0x11179f84u32; cpu.push(v); }
  pc = 0x1109f386; continue;
 }
 0x1109f386 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109f38f); f_11001fb0(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1109f39b); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109f3ae); f_11001fb0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1109f3db; continue; }
  pc = 0x1109f3bb; continue;
 }
 0x1109f3bb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x1109f3d7; continue; }
  pc = 0x1109f3cc; continue;
 }
 0x1109f3cc => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x1109f3d7; continue; }
  pc = 0x1109f3d0; continue;
 }
 0x1109f3d0 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1109f3d7); f_11007780(cpu);
  pc = 0x1109f3d7; continue;
 }
 0x1109f3d7 => {
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109f3db; continue;
 }
 0x1109f3db => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x1109f3e8; continue; }
  pc = 0x1109f3e2; continue;
 }
 0x1109f3e2 => {
  { let v: u32 = cpu.esi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1109f3ef; continue;
 }
 0x1109f3e8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1109f3ef; continue;
 }
 0x1109f3ef => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1109f476; continue; }
  pc = 0x1109f3fc; continue;
 }
 0x1109f3fc => {
  { let v: u32 = 0x24u32; cpu.ebp = v; }
  pc = 0x1109f401; continue;
 }
 0x1109f401 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1109f43a; continue; }
  pc = 0x1109f408; continue;
 }
 0x1109f408 => {
  { cpu.sub32(cpu.ebp, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x1109f43a; continue; }
  pc = 0x1109f40d; continue;
 }
 0x1109f40d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1109f43a; continue; }
  pc = 0x1109f414; continue;
 }
 0x1109f414 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109f41c; continue; }
  pc = 0x1109f418; continue;
 }
 0x1109f418 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109f42c; continue; }
  pc = 0x1109f41c; continue;
 }
 0x1109f41c => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109f429); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109f42c; continue;
 }
 0x1109f42c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.edx).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x1109f438); f_1109d580(cpu);
  pc = 0x1109f44e; continue;
 }
 0x1109f43a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109f446); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x1109f44e; continue;
 }
 0x1109f44e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179f80u32; cpu.push(v); }
  cpu.push(0x1109f459); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109f466); f_11001fb0(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109f401; continue; }
  pc = 0x1109f472; continue;
 }
 0x1109f472 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x1109f476; continue;
 }
 0x1109f476 => {
  { let v = 0x1116e858u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109f484); f_11001fb0(cpu);
  { let v: u32 = cpu.r32(0x111a87f0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1109f4b8; continue; }
  pc = 0x1109f490; continue;
 }
 0x1109f490 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x1109f497); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11195238u32; cpu.push(v); }
  cpu.push(0x1109f4a2); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f4eb; continue; }
  pc = 0x1109f4a9; continue;
 }
 0x1109f4a9 => {
  { let v: u32 = cpu.r32(0x111a87f0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x1109f4eb; continue; }
  pc = 0x1109f4b8; continue;
 }
 0x1109f4b8 => {
  { let v: u32 = cpu.r32(0x111a8880u32); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.edx)), 0x2u32); }
  if !cpu.zf { pc = 0x1109f4d6; continue; }
  pc = 0x1109f4c4; continue;
 }
 0x1109f4c4 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e0u32); cpu.push(0x1109f4d1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109f4eb; continue;
 }
 0x1109f4d6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111778fcu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x1109f4e8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109f4eb; continue;
 }
 0x1109f4eb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f528; continue; }
  pc = 0x1109f4fb; continue;
 }
 0x1109f4fb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x1109f528; continue; }
  pc = 0x1109f50c; continue;
 }
 0x1109f50c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1109f528; continue; }
  pc = 0x1109f510; continue;
 }
 0x1109f510 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f51f; continue; }
  pc = 0x1109f516; continue;
 }
 0x1109f516 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109f51c); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109f51f; continue;
 }
 0x1109f51f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1109f525); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109f528; continue;
 }
 0x1109f528 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109f540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109f540); }
 let mut pc: u32 = 0x1109f540;
 loop { match pc {
 0x1109f540 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ebp, cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1109f563; continue; }
  pc = 0x1109f553; continue;
 }
 0x1109f553 => {
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109f563; continue;
 }
 0x1109f563 => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x1109f606; continue; }
  pc = 0x1109f577; continue;
 }
 0x1109f577 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x1109f579; continue;
 }
 0x1109f579 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x1109f5e2; continue; }
  pc = 0x1109f57d; continue;
 }
 0x1109f57d => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109f589); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109f599); f_110de6f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f5de; continue; }
  pc = 0x1109f5a9; continue;
 }
 0x1109f5a9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x1109f5d6; continue; }
  pc = 0x1109f5ba; continue;
 }
 0x1109f5ba => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1109f5d6; continue; }
  pc = 0x1109f5be; continue;
 }
 0x1109f5be => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f5cd; continue; }
  pc = 0x1109f5c4; continue;
 }
 0x1109f5c4 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109f5ca); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109f5cd; continue;
 }
 0x1109f5cd => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1109f5d3); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109f5d6; continue;
 }
 0x1109f5d6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109f5de; continue;
 }
 0x1109f5de => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1109f5f4; continue; }
  pc = 0x1109f5e2; continue;
 }
 0x1109f5e2 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109f5f1); f_1109f0f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109f5f4; continue;
 }
 0x1109f5f4 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x1109f579; continue; }
  pc = 0x1109f604; continue;
 }
 0x1109f604 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1109f606; continue;
 }
 0x1109f606 => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179fecu32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x1109f622); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109f630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109f630); }
 let mut pc: u32 = 0x1109f630;
 loop { match pc {
 0x1109f630 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c24bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x408u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109f668); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x420u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x1109f86d; continue; }
  pc = 0x1109f687; continue;
 }
 0x1109f687 => {
  { let v: u32 = 0x11179f70u32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x1109f6b1; continue; }
  pc = 0x1109f690; continue;
 }
 0x1109f690 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109f69c); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x1109f7c0; continue;
 }
 0x1109f6b1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x1109f70a; continue; }
  pc = 0x1109f6b9; continue;
 }
 0x1109f6b9 => {
  { let v: u32 = 0x11179f70u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109f6d8); f_11116d20(cpu);
  { let v: u32 = 0x11179f70u32; cpu.edi = v; }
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1109f7bc; continue;
 }
 0x1109f70a => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x11179f70u32); }
  if cpu.zf { pc = 0x1109f7c0; continue; }
  pc = 0x1109f716; continue;
 }
 0x1109f716 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109f71f); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x11179f70u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109f770; continue; }
  pc = 0x1109f72c; continue;
 }
 0x1109f72c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x11179f70u32); }
  if cpu.cf { pc = 0x1109f770; continue; }
  pc = 0x1109f739; continue;
 }
 0x1109f739 => {
  { let v: u8 = cpu.r8(0x11179f70u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x11179f70u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1109f761; continue; }
  pc = 0x1109f74c; continue;
 }
 0x1109f74c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x11179f70u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109f74c; continue; }
  pc = 0x1109f761; continue;
 }
 0x1109f761 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1109f7c0; continue;
 }
 0x1109f770 => {
  { let v: u32 = 0x11179f70u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1109f78f); f_11116d20(cpu);
  { let v: u32 = 0x11179f70u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1109f7bc; continue;
 }
 0x1109f7bc => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x1109f7c0; continue;
 }
 0x1109f7c0 => {
  { let v: u8 = cpu.r8(0x44u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1109f7f2; continue; }
  pc = 0x1109f7c9; continue;
 }
 0x1109f7c9 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  cpu.push(0x1109f7d7); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f7ea; continue; }
  pc = 0x1109f7df; continue;
 }
 0x1109f7df => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109f7ea; continue; }
  pc = 0x1109f7e6; continue;
 }
 0x1109f7e6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1109f7ef; continue;
 }
 0x1109f7ea => {
  { let v: u32 = 0x1118fd20u32; cpu.eax = v; }
  pc = 0x1109f7ef; continue;
 }
 0x1109f7ef => {
  { let v: u8 = 0x2au8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1109f7f2; continue;
 }
 0x1109f7f2 => {
  { cpu.and8(cpu.r8(0x44u32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x1109f823; continue; }
  pc = 0x1109f7f8; continue;
 }
 0x1109f7f8 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  cpu.push(0x1109f804); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f81b; continue; }
  pc = 0x1109f80c; continue;
 }
 0x1109f80c => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1109f81b; continue; }
  pc = 0x1109f810; continue;
 }
 0x1109f810 => {
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x1109f81b; continue; }
  pc = 0x1109f815; continue;
 }
 0x1109f815 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x1109f820; continue;
 }
 0x1109f81b => {
  { let v: u32 = 0x1118fd20u32; cpu.eax = v; }
  pc = 0x1109f820; continue;
 }
 0x1109f820 => {
  { let v: u8 = 0x43u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1109f823; continue;
 }
 0x1109f823 => {
  { cpu.and8(cpu.r8(0x44u32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x1109f851; continue; }
  pc = 0x1109f829; continue;
 }
 0x1109f829 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109f832); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f849; continue; }
  pc = 0x1109f83a; continue;
 }
 0x1109f83a => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1109f849; continue; }
  pc = 0x1109f83e; continue;
 }
 0x1109f83e => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x1109f849; continue; }
  pc = 0x1109f843; continue;
 }
 0x1109f843 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x1109f84e; continue;
 }
 0x1109f849 => {
  { let v: u32 = 0x1118fd20u32; cpu.eax = v; }
  pc = 0x1109f84e; continue;
 }
 0x1109f84e => {
  { let v: u8 = 0x25u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1109f851; continue;
 }
 0x1109f851 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109f85a); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f888; continue; }
  pc = 0x1109f862; continue;
 }
 0x1109f862 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109f888; continue; }
  pc = 0x1109f869; continue;
 }
 0x1109f869 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  pc = 0x1109f88d; continue;
 }
 0x1109f86d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x428u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1117a068u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109f883); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109f8cb; continue;
 }
 0x1109f888 => {
  { let v: u32 = 0x1118fd20u32; cpu.ecx = v; }
  pc = 0x1109f88d; continue;
 }
 0x1109f88d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1109f8aa; continue; }
  pc = 0x1109f896; continue;
 }
 0x1109f896 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x430u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x1117a060u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x1109f8bc; continue;
 }
 0x1109f8aa => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x428u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a058u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x1109f8bc; continue;
 }
 0x1109f8bc => {
  cpu.push(0x1109f8c1); f_1109d210(cpu);
  { let v: u32 = cpu.r32(0x438u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1109f8cb; continue;
 }
 0x1109f8cb => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  if cpu.zf { pc = 0x1109f970; continue; }
  pc = 0x1109f8dd; continue;
 }
 0x1109f8dd => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f8e8; continue; }
  pc = 0x1109f8e1; continue;
 }
 0x1109f8e1 => {
  { let v = 0x1117a050u32; cpu.push(v); }
  pc = 0x1109f8ed; continue;
 }
 0x1109f8e8 => {
  { let v = 0x1117a04cu32; cpu.push(v); }
  pc = 0x1109f8ed; continue;
 }
 0x1109f8ed => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109f8f3); f_1109d210(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1109f957; continue; }
  pc = 0x1109f903; continue;
 }
 0x1109f903 => {
  { let v: u32 = 0x44u32; cpu.ebp = v; }
  pc = 0x1109f908; continue;
 }
 0x1109f908 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109f911; continue; }
  pc = 0x1109f90c; continue;
 }
 0x1109f90c => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109f921; continue; }
  pc = 0x1109f911; continue;
 }
 0x1109f911 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1109f91e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109f921; continue;
 }
 0x1109f921 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x1109f92d); f_1109e670(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf == cpu.of) { pc = 0x1109f947; continue; }
  pc = 0x1109f939; continue;
 }
 0x1109f939 => {
  { let v = 0x1117a048u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109f944); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1109f947; continue;
 }
 0x1109f947 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x44u32); cpu.ebp = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109f908; continue; }
  pc = 0x1109f953; continue;
 }
 0x1109f953 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x1109f957; continue;
 }
 0x1109f957 => {
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f969; continue; }
  pc = 0x1109f962; continue;
 }
 0x1109f962 => {
  { let v = 0x1117a034u32; cpu.push(v); }
  pc = 0x1109f980; continue;
 }
 0x1109f969 => {
  { let v = 0x1117a030u32; cpu.push(v); }
  pc = 0x1109f980; continue;
 }
 0x1109f970 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f97b; continue; }
  pc = 0x1109f974; continue;
 }
 0x1109f974 => {
  { let v = 0x1117a024u32; cpu.push(v); }
  pc = 0x1109f980; continue;
 }
 0x1109f97b => {
  { let v = 0x1116e858u32; cpu.push(v); }
  pc = 0x1109f980; continue;
 }
 0x1109f980 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109f986); f_1109d210(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x1109fa36; continue; }
  pc = 0x1109f994; continue;
 }
 0x1109f994 => {
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1109fa07; continue; }
  pc = 0x1109f9a6; continue;
 }
 0x1109f9a6 => {
  { let v: u8 = 0xau8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x1109f9a8; continue;
 }
 0x1109f9a8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1109f9ea; continue; }
  pc = 0x1109f9af; continue;
 }
 0x1109f9af => {
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109f9d7; continue; }
  pc = 0x1109f9ba; continue;
 }
 0x1109f9ba => {
  { let v: u8 = 0x3cu8; cpu.w8(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u8 = 0x42u8; cpu.w8(0x19u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u8 = 0x52u8; cpu.w8(0x1au32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u8 = 0x3eu8; cpu.w8(0x1bu32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.edx.wrapping_add(0x5u32); cpu.edx = v; }
  pc = 0x1109f9ef; continue;
 }
 0x1109f9d7 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u8 = 0x9u8; cpu.w8(0x19u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u8 = 0x9u8; cpu.w8(0x1au32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.edx.wrapping_add(0x3u32); cpu.edx = v; }
  pc = 0x1109f9ef; continue;
 }
 0x1109f9ea => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x1109f9ef; continue;
 }
 0x1109f9ef => {
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if cpu.cf { pc = 0x1109f9a8; continue; }
  pc = 0x1109fa00; continue;
 }
 0x1109fa00 => {
  { let v: u32 = cpu.r32(0x428u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1109fa07; continue;
 }
 0x1109fa07 => {
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109fa23; continue; }
  pc = 0x1109fa17; continue;
 }
 0x1109fa17 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1117a014u32; cpu.push(v); }
  pc = 0x1109fa2d; continue;
 }
 0x1109fa23 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a00cu32; cpu.push(v); }
  pc = 0x1109fa2d; continue;
 }
 0x1109fa2d => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1109fa33); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109fa36; continue;
 }
 0x1109fa36 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x420u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109fa76; continue; }
  pc = 0x1109fa49; continue;
 }
 0x1109fa49 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x1109fa76; continue; }
  pc = 0x1109fa5a; continue;
 }
 0x1109fa5a => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1109fa76; continue; }
  pc = 0x1109fa5e; continue;
 }
 0x1109fa5e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1109fa6d; continue; }
  pc = 0x1109fa64; continue;
 }
 0x1109fa64 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109fa6a); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109fa6d; continue;
 }
 0x1109fa6d => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1109fa73); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1109fa76; continue;
 }
 0x1109fa76 => {
  { let v: u32 = cpu.r32(0x418u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x414u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109faa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109faa0); }
 let mut pc: u32 = 0x1109faa0;
 loop { match pc {
 0x1109faa0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ecx)), 0x40u8); }
  if !cpu.zf { pc = 0x1109fac1; continue; }
  pc = 0x1109faaa; continue;
 }
 0x1109faaa => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5fu8); }
  if cpu.zf { pc = 0x1109fac1; continue; }
  pc = 0x1109fab2; continue;
 }
 0x1109fab2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109fac1); f_1109f630(cpu);
  pc = 0x1109fac1; continue;
 }
 0x1109fac1 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109fad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109fad0); }
 let mut pc: u32 = 0x1109fad0;
 loop { match pc {
 0x1109fad0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c290u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109faff); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109fb1c); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109fb3c); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x111a88a4u32); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1109fbb9; continue; }
  pc = 0x1109fb53; continue;
 }
 0x1109fb53 => {
  { let v = 0x11179f74u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x1109fb5e); cpu.call(t);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1109fb77; continue; }
  pc = 0x1109fb6e; continue;
 }
 0x1109fb6e => {
  cpu.push(0x1109fb73); f_11006d80(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109fb77; continue;
 }
 0x1109fb77 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1109fb8d; continue; }
  pc = 0x1109fb84; continue;
 }
 0x1109fb84 => {
  cpu.push(0x1109fb89); f_11006d80(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109fb8d; continue;
 }
 0x1109fb8d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1109ff5a; continue; }
  pc = 0x1109fba1; continue;
 }
 0x1109fba1 => {
  cpu.push(0x1109fba6); f_11006d80(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1109fbb9 => {
  { cpu.sub32(cpu.r32(0x40u32.wrapping_add(cpu.esp)), cpu.ebx); }
  if cpu.zf { pc = 0x1109fcaa; continue; }
  pc = 0x1109fbc3; continue;
 }
 0x1109fbc3 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1109fd56; continue; }
  pc = 0x1109fbcf; continue;
 }
 0x1109fbcf => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x1109fd56; continue; }
  pc = 0x1109fbd8; continue;
 }
 0x1109fbd8 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109fbf9); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x11172d24u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x3u8; cpu.w8(0x40u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109fc3c); f_1100e900(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x1109fc58); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1109fc78; continue; }
  pc = 0x1109fc6b; continue;
 }
 0x1109fc6b => {
  cpu.push(0x1109fc70); f_11006d80(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1109fc78; continue;
 }
 0x1109fc78 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1109fc8a; continue; }
  pc = 0x1109fc85; continue;
 }
 0x1109fc85 => {
  cpu.push(0x1109fc8a); f_11006d80(cpu);
  pc = 0x1109fc8a; continue;
 }
 0x1109fc8a => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1109fc8c; continue;
 }
 0x1109fc8c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x11172d20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109fc9d); f_1113a33a(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x1109ff2d; continue; }
  pc = 0x1109fcaa; continue;
 }
 0x1109fcaa => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1109fcc4; continue; }
  pc = 0x1109fcb6; continue;
 }
 0x1109fcb6 => {
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109fcc4; continue;
 }
 0x1109fcc4 => {
  { let v = 0x1117a0c0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1109fccf); f_1109d210(cpu);
  { let v = 0x1117a0a8u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1109fcda); f_1109d210(cpu);
  { let v: u32 = cpu.r32(0x111a88a4u32); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1109feda; continue; }
  pc = 0x1109fd01; continue;
 }
 0x1109fd01 => {
  { let v: u32 = cpu.r32(0x111a88a4u32); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1109fd0d); f_110a35c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, 4u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x1ffu32; cpu.ebx = v; }
  cpu.push(0x1109fd27); f_1100fc50(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x38u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109fd36); f_110021e0(cpu);
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109fd44); f_11001840(cpu);
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1109fe93; continue; }
  pc = 0x1109fd4d; continue;
 }
 0x1109fd4d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x40u32.wrapping_add(cpu.esp))); cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  pc = 0x1109fec7; continue;
 }
 0x1109fd56 => {
  { let v: u32 = 0x1117a09cu32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x1109fd80; continue; }
  pc = 0x1109fd5f; continue;
 }
 0x1109fd5f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109fd6b); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x1109fc8c; continue;
 }
 0x1109fd80 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1109fdd9; continue; }
  pc = 0x1109fd88; continue;
 }
 0x1109fd88 => {
  { let v: u32 = 0x1117a09cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109fda7); f_11116d20(cpu);
  { let v: u32 = 0x1117a09cu32; cpu.edi = v; }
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1109fc8c; continue;
 }
 0x1109fdd9 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1117a09cu32); }
  if cpu.zf { pc = 0x1109fc8c; continue; }
  pc = 0x1109fde5; continue;
 }
 0x1109fde5 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1109fdee); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1117a09cu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1109fe42; continue; }
  pc = 0x1109fdfb; continue;
 }
 0x1109fdfb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1117a09cu32); }
  if cpu.cf { pc = 0x1109fe42; continue; }
  pc = 0x1109fe08; continue;
 }
 0x1109fe08 => {
  { let v: u8 = cpu.r8(0x1117a09cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1117a09cu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1109fe30; continue; }
  pc = 0x1109fe1b; continue;
 }
 0x1109fe1b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1117a09cu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1109fe1b; continue; }
  pc = 0x1109fe30; continue;
 }
 0x1109fe30 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1109fc8c; continue;
 }
 0x1109fe42 => {
  { let v: u32 = 0x1117a09cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1109fe61); f_11116d20(cpu);
  { let v: u32 = 0x1117a09cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1109fc8c; continue;
 }
 0x1109fe93 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1109feb4; continue; }
  pc = 0x1109fe9b; continue;
 }
 0x1109fe9b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1109fead); f_110de6f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1109fec7; continue; }
  pc = 0x1109feb4; continue;
 }
 0x1109feb4 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109fec7); f_1109f630(cpu);
  pc = 0x1109fec7; continue;
 }
 0x1109fec7 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1109fd01; continue; }
  pc = 0x1109fed4; continue;
 }
 0x1109fed4 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1109feda; continue;
 }
 0x1109feda => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11179f04u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1109feed); f_1109d210(cpu);
  { let v: u32 = cpu.r32(0x111a53ecu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x1109ff0e; continue; }
  pc = 0x1109fefb; continue;
 }
 0x1109fefb => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1109ff0e; continue; }
  pc = 0x1109feff; continue;
 }
 0x1109feff => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11179ee8u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1109ff0b); f_1109d210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109ff0e; continue;
 }
 0x1109ff0e => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x1109ff2d; continue; }
  pc = 0x1109ff12; continue;
 }
 0x1109ff12 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a07cu32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x1109ff24); cpu.call(t);
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1109ff2a); f_1113a28c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1109ff2d; continue;
 }
 0x1109ff2d => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109ff3b); f_11001840(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109ff49); f_11001840(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1109ff5a); f_11001840(cpu);
  pc = 0x1109ff5a; continue;
 }
 0x1109ff5a => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1109ff70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1109ff70); }
 let mut pc: u32 = 0x1109ff70;
 loop { match pc {
 0x1109ff70 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c2d7u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x1109ff8e); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1109ffa1; continue; }
  pc = 0x1109ff97; continue;
 }
 0x1109ff97 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1109ffa3; continue;
 }
 0x1109ffa1 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1109ffa3; continue;
 }
 0x1109ffa3 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111a8898u32, v); }
  cpu.push(0x1109ffb9); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a0041; continue; }
  pc = 0x1109ffce; continue;
 }
 0x1109ffce => {
  { let v: u32 = 0x1116e2b4u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a0026; continue; }
  pc = 0x1109ffda; continue;
 }
 0x1109ffda => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1109fff4); f_11116d20(cpu);
  { let v: u32 = 0x1116e2b4u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a0043; continue;
 }
 0x110a0026 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110a0031); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a0043; continue;
 }
 0x110a0041 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110a0043; continue;
 }
 0x110a0043 => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x110a005a; continue; }
  pc = 0x110a0051; continue;
 }
 0x110a0051 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a005a); f_11065390(cpu);
  pc = 0x110a005a; continue;
 }
 0x110a005a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a006f; continue; }
  pc = 0x110a0064; continue;
 }
 0x110a0064 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a006f); f_11065390(cpu);
  pc = 0x110a006f; continue;
 }
 0x110a006f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x111a8680u32, v); }
  cpu.push(0x110a008d); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110a00a0; continue; }
  pc = 0x110a0094; continue;
 }
 0x110a0094 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a00a2; continue;
 }
 0x110a00a0 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110a00a2; continue;
 }
 0x110a00a2 => {
  { let v: u32 = cpu.esi; cpu.w32(0x111a889cu32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a00bb; continue; }
  pc = 0x110a00b2; continue;
 }
 0x110a00b2 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a00bb); f_11065390(cpu);
  pc = 0x110a00bb; continue;
 }
 0x110a00bb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a00d0; continue; }
  pc = 0x110a00c5; continue;
 }
 0x110a00c5 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a00d0); f_11065390(cpu);
  pc = 0x110a00d0; continue;
 }
 0x110a00d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a00e6); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110a00f9; continue; }
  pc = 0x110a00ed; continue;
 }
 0x110a00ed => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a00fb; continue;
 }
 0x110a00f9 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110a00fb; continue;
 }
 0x110a00fb => {
  { let v: u32 = cpu.esi; cpu.w32(0x111a88a0u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a0114; continue; }
  pc = 0x110a010b; continue;
 }
 0x110a010b => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a0114); f_11065390(cpu);
  pc = 0x110a0114; continue;
 }
 0x110a0114 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a0129; continue; }
  pc = 0x110a011e; continue;
 }
 0x110a011e => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a0129); f_11065390(cpu);
  pc = 0x110a0129; continue;
 }
 0x110a0129 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x111a8680u32); cpu.edx = v; }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a0145); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x110a0159; continue; }
  pc = 0x110a014f; continue;
 }
 0x110a014f => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a015b; continue;
 }
 0x110a0159 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a015b; continue;
 }
 0x110a015b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x111a88a8u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x111a8698u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x111a8684u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111a88a4u32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a0190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a0190); }
 let mut pc: u32 = 0x110a0190;
 loop { match pc {
 0x110a0190 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110a0198); f_11065c60(cpu);
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x111555ccu32; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x111555c0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a01d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a01d0); }
 let mut pc: u32 = 0x110a01d0;
 loop { match pc {
 0x110a01d0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110a01d8); f_110a1010(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x110a01e8; continue; }
  pc = 0x110a01df; continue;
 }
 0x110a01df => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a01e5); f_1109e8a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110a01e8; continue;
 }
 0x110a01e8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a01f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a01f0); }
 let mut pc: u32 = 0x110a01f0;
 loop { match pc {
 0x110a01f0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c32cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a0217); f_11065c60(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111555ccu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x110a023e); f_11006e90(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x111555c0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a026b; continue; }
  pc = 0x110a0266; continue;
 }
 0x110a0266 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a027b; continue; }
  pc = 0x110a026b; continue;
 }
 0x110a026b => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a0278); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a027b; continue;
 }
 0x110a027b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xcu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1ff0u32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a0519; continue; }
  pc = 0x110a02cc; continue;
 }
 0x110a02cc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a02da); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x110a02ef; continue; }
  pc = 0x110a02e3; continue;
 }
 0x110a02e3 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x110a02f1; continue;
 }
 0x110a02ef => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110a02f1; continue;
 }
 0x110a02f1 => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a031b; continue; }
  pc = 0x110a02fd; continue;
 }
 0x110a02fd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x110a030b; continue; }
  pc = 0x110a0304; continue;
 }
 0x110a0304 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a030b); cpu.call(t);
  pc = 0x110a030b; continue;
 }
 0x110a030b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110a0425; continue;
 }
 0x110a031b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a0385; continue; }
  pc = 0x110a0329; continue;
 }
 0x110a0329 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110a0339); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x4u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a0376; continue; }
  pc = 0x110a0349; continue;
 }
 0x110a0349 => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a0365); f_11139ec9(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110a0425; continue;
 }
 0x110a0376 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110a0425; continue;
 }
 0x110a0385 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a038f; continue; }
  pc = 0x110a038c; continue;
 }
 0x110a038c => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110a038f; continue;
 }
 0x110a038f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a03a2); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x5u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a03d4; continue; }
  pc = 0x110a03b2; continue;
 }
 0x110a03b2 => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a03ce); f_11139ec9(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x110a03d6; continue;
 }
 0x110a03d4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a03d6; continue;
 }
 0x110a03d6 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0412; continue; }
  pc = 0x110a03eb; continue;
 }
 0x110a03eb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a03ff); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x24u32); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110a03eb; continue; }
  pc = 0x110a0412; continue;
 }
 0x110a0412 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a0421; continue; }
  pc = 0x110a041a; continue;
 }
 0x110a041a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a0421); cpu.call(t);
  pc = 0x110a0421; continue;
 }
 0x110a0421 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110a0425; continue;
 }
 0x110a0425 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110a0519; continue; }
  pc = 0x110a0436; continue;
 }
 0x110a0436 => {
  { let v: u32 = 0x24u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a0449; continue;
 }
 0x110a0441 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x110a0449; continue;
 }
 0x110a0449 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a045b; continue; }
  pc = 0x110a0450; continue;
 }
 0x110a0450 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a046b; continue; }
  pc = 0x110a045b; continue;
 }
 0x110a045b => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a0468); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a046b; continue;
 }
 0x110a046b => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a0484; continue; }
  pc = 0x110a047b; continue;
 }
 0x110a047b => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110a0484); f_11028600(cpu);
  pc = 0x110a0484; continue;
 }
 0x110a0484 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a0498; continue; }
  pc = 0x110a048e; continue;
 }
 0x110a048e => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a0498); f_11028600(cpu);
  pc = 0x110a0498; continue;
 }
 0x110a0498 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a04c6); f_110021e0(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110a04e6); f_1100ba10(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x24u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0441; continue; }
  pc = 0x110a0519; continue;
 }
 0x110a0519 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a0530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a0530); }
 let mut pc: u32 = 0x110a0530;
 loop { match pc {
 0x110a0530 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c37cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a0557); f_11065c60(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111555ccu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x110a057e); f_11006e90(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = 0x111555c0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x110a05a2; continue; }
  pc = 0x110a0592; continue;
 }
 0x110a0592 => {
  { let v = 0x1117a0d8u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a059f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a05a2; continue;
 }
 0x110a05a2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.ebx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a05c0; continue; }
  pc = 0x110a05bb; continue;
 }
 0x110a05bb => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a05d0; continue; }
  pc = 0x110a05c0; continue;
 }
 0x110a05c0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a05cd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a05d0; continue;
 }
 0x110a05d0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xcu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1ff0u32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a0869; continue; }
  pc = 0x110a0625; continue;
 }
 0x110a0625 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a0633); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x110a0648; continue; }
  pc = 0x110a063c; continue;
 }
 0x110a063c => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110a064a; continue;
 }
 0x110a0648 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a064a; continue;
 }
 0x110a064a => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a0672; continue; }
  pc = 0x110a0656; continue;
 }
 0x110a0656 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x110a0663; continue; }
  pc = 0x110a065c; continue;
 }
 0x110a065c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a0663); cpu.call(t);
  pc = 0x110a0663; continue;
 }
 0x110a0663 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a0777; continue;
 }
 0x110a0672 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a06d9; continue; }
  pc = 0x110a067f; continue;
 }
 0x110a067f => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110a068f); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x4u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a06cb; continue; }
  pc = 0x110a069f; continue;
 }
 0x110a069f => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a06bb); f_11139ec9(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a0777; continue;
 }
 0x110a06cb => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a0777; continue;
 }
 0x110a06d9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a06e3; continue; }
  pc = 0x110a06e0; continue;
 }
 0x110a06e0 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a06e3; continue;
 }
 0x110a06e3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a06f6); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x5u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a0728; continue; }
  pc = 0x110a0706; continue;
 }
 0x110a0706 => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a0722); f_11139ec9(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x110a072a; continue;
 }
 0x110a0728 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a072a; continue;
 }
 0x110a072a => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0764; continue; }
  pc = 0x110a073e; continue;
 }
 0x110a073e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  cpu.push(0x110a0751); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x24u32); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110a073e; continue; }
  pc = 0x110a0764; continue;
 }
 0x110a0764 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a0773; continue; }
  pc = 0x110a076c; continue;
 }
 0x110a076c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a0773); cpu.call(t);
  pc = 0x110a0773; continue;
 }
 0x110a0773 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110a0777; continue;
 }
 0x110a0777 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110a0869; continue; }
  pc = 0x110a0788; continue;
 }
 0x110a0788 => {
  { let v: u32 = 0x24u32; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a079b; continue;
 }
 0x110a0793 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x110a079b; continue;
 }
 0x110a079b => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a07ad; continue; }
  pc = 0x110a07a2; continue;
 }
 0x110a07a2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a07bd; continue; }
  pc = 0x110a07ad; continue;
 }
 0x110a07ad => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a07ba); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a07bd; continue;
 }
 0x110a07bd => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.edi).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a07d5; continue; }
  pc = 0x110a07cc; continue;
 }
 0x110a07cc => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a07d5); f_11028600(cpu);
  pc = 0x110a07d5; continue;
 }
 0x110a07d5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a07e9; continue; }
  pc = 0x110a07df; continue;
 }
 0x110a07df => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a07e9); f_11028600(cpu);
  pc = 0x110a07e9; continue;
 }
 0x110a07e9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a0816); f_110021e0(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x110a0836); f_1100ba10(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x24u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0793; continue; }
  pc = 0x110a0869; continue;
 }
 0x110a0869 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a0880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a0880); }
 let mut pc: u32 = 0x110a0880;
 loop { match pc {
 0x110a0880 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c3b6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a08a5); f_11065c60(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x34u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111555ccu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x110a08d0); f_11006e90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111555c0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110a08ed; continue; }
  pc = 0x110a08e8; continue;
 }
 0x110a08e8 => {
  cpu.push(0x110a08ed); f_1109ff70(cpu);
  pc = 0x110a08ed; continue;
 }
 0x110a08ed => {
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.esp)), cpu.edi); }
  if cpu.zf { pc = 0x110a09e8; continue; }
  pc = 0x110a08f7; continue;
 }
 0x110a08f7 => {
  { cpu.sub32(cpu.r32(0x111a8898u32), cpu.edi); }
  if cpu.zf { pc = 0x110a09e8; continue; }
  pc = 0x110a0903; continue;
 }
 0x110a0903 => {
  { cpu.sub32(cpu.r32(0x111a88a8u32), cpu.edi); }
  if cpu.zf { pc = 0x110a0910; continue; }
  pc = 0x110a090b; continue;
 }
 0x110a090b => {
  cpu.push(0x110a0910); f_1109eaf0(cpu);
  pc = 0x110a0910; continue;
 }
 0x110a0910 => {
  { let v: u32 = cpu.r32(0x111a8624u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x111a8888u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x111a87f4u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.edx; cpu.w32(0x111a8624u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x111a8888u32, v); }
  if cpu.zf { pc = 0x110a097f; continue; }
  pc = 0x110a0934; continue;
 }
 0x110a0934 => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.ebx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0941; continue; }
  pc = 0x110a093c; continue;
 }
 0x110a093c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0951; continue; }
  pc = 0x110a0941; continue;
 }
 0x110a0941 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a094e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a0951; continue;
 }
 0x110a0951 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a0966); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a097f; continue; }
  pc = 0x110a096d; continue;
 }
 0x110a096d => {
  { let v: u32 = cpu.r32(0x111a86ccu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x111a86ccu32, v); }
  { let v: u32 = cpu.r32(0x111a87f4u32); cpu.eax = v; }
  pc = 0x110a09ea; continue;
 }
 0x110a097f => {
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x110a09e8; continue; }
  pc = 0x110a0990; continue;
 }
 0x110a0990 => {
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 1u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a09a1); f_110a35c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a09af); f_110a35c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a09c0); f_11144cc0(cpu);
  { let v: u32 = cpu.r32(0x111a8888u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0x111a8888u32, v); }
  if (cpu.sf == cpu.of) { pc = 0x110a09d9; continue; }
  pc = 0x110a09d4; continue;
 }
 0x110a09d4 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.ebp = v; }
  pc = 0x110a09e2; continue;
 }
 0x110a09d9 => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0a6b; continue; }
  pc = 0x110a09df; continue;
 }
 0x110a09df => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x110a09e2; continue;
 }
 0x110a09e2 => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x110a0990; continue; }
  pc = 0x110a09e6; continue;
 }
 0x110a09e6 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a09e8; continue;
 }
 0x110a09e8 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a09ea; continue;
 }
 0x110a09ea => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edx)), cpu.edi); }
  if !cpu.zf { pc = 0x110a0b6a; continue; }
  pc = 0x110a09fe; continue;
 }
 0x110a09fe => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x110a0a05); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  { let v: u8 = 0x3u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a0a95; continue; }
  pc = 0x110a0a17; continue;
 }
 0x110a0a17 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110a0a7a; continue; }
  pc = 0x110a0a22; continue;
 }
 0x110a0a22 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a0a3d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a0a97; continue;
 }
 0x110a0a6b => {
  { let v: u32 = cpu.edi; cpu.w32(0x111a87f4u32, v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a09ea; continue;
 }
 0x110a0a7a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110a0a85); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a0a97; continue;
 }
 0x110a0a95 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110a0a97; continue;
 }
 0x110a0a97 => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.esi = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x110a0aaf; continue; }
  pc = 0x110a0aa6; continue;
 }
 0x110a0aa6 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a0aaf); f_11065390(cpu);
  pc = 0x110a0aaf; continue;
 }
 0x110a0aaf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a0ac4; continue; }
  pc = 0x110a0ab9; continue;
 }
 0x110a0ab9 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a0ac4); f_11065390(cpu);
  pc = 0x110a0ac4; continue;
 }
 0x110a0ac4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  if !cpu.zf { pc = 0x110a0ae7; continue; }
  pc = 0x110a0ae5; continue;
 }
 0x110a0ae5 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110a0ae7; continue;
 }
 0x110a0ae7 => {
  { let v: u32 = cpu.r32(0x111a889cu32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x110a0afa; continue; }
  pc = 0x110a0af1; continue;
 }
 0x110a0af1 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a0afa); f_11065390(cpu);
  pc = 0x110a0afa; continue;
 }
 0x110a0afa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a0b0e; continue; }
  pc = 0x110a0b04; continue;
 }
 0x110a0b04 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a0b0e); f_11065390(cpu);
  pc = 0x110a0b0e; continue;
 }
 0x110a0b0e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x110a0b37; continue; }
  pc = 0x110a0b2e; continue;
 }
 0x110a0b2e => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a0b37); f_11065390(cpu);
  pc = 0x110a0b37; continue;
 }
 0x110a0b37 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a0b4c; continue; }
  pc = 0x110a0b41; continue;
 }
 0x110a0b41 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a0b4c); f_11065390(cpu);
  pc = 0x110a0b4c; continue;
 }
 0x110a0b4c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x111a88a8u32, v); }
  pc = 0x110a0b6e; continue;
 }
 0x110a0b6a => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110a0b6e; continue;
 }
 0x110a0b6e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0b84; continue; }
  pc = 0x110a0b7f; continue;
 }
 0x110a0b7f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0b94; continue; }
  pc = 0x110a0b84; continue;
 }
 0x110a0b84 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a0b91); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a0b94; continue;
 }
 0x110a0b94 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffcu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp & 0xfffffff3u32; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0x1fffu32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x111a889cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a0c1d); f_110a35c0(cpu);
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x110a0c24; continue; }
  pc = 0x110a0c22; continue;
 }
 0x110a0c22 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x110a0c24; continue;
 }
 0x110a0c24 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x110a0c2e; continue; }
  pc = 0x110a0c2a; continue;
 }
 0x110a0c2a => {
  { let v: u32 = cpu.ecx | cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a0c2e; continue;
 }
 0x110a0c2e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x1ffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax & 0xffffe00fu32; cpu.eax = v; }
  { let v: u32 = cpu.edx | cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x110a0c76; continue; }
  pc = 0x110a0c59; continue;
 }
 0x110a0c59 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x5fu8); }
  if cpu.zf { pc = 0x110a0c76; continue; }
  pc = 0x110a0c62; continue;
 }
 0x110a0c62 => {
  { let v: u32 = cpu.r32(0x111a88a4u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a0c72); f_11136960(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x110a0c76; continue;
 }
 0x110a0c76 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a0c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a0c90); }
 let mut pc: u32 = 0x110a0c90;
 loop { match pc {
 0x110a0c90 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c3dbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a0cb7); f_11065c60(cpu);
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x34u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x38u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x3cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x111555ccu32; cpu.w32(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x111555c0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u8 = 0x2u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a0ce6; continue; }
  pc = 0x110a0ce1; continue;
 }
 0x110a0ce1 => {
  cpu.push(0x110a0ce6); f_1109ff70(cpu);
  pc = 0x110a0ce6; continue;
 }
 0x110a0ce6 => {
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.esp)), cpu.ebp); }
  if !cpu.zf { pc = 0x110a0cf3; continue; }
  pc = 0x110a0cec; continue;
 }
 0x110a0cec => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a0e0d; continue;
 }
 0x110a0cf3 => {
  { cpu.sub32(cpu.r32(0x111a8898u32), cpu.ebp); }
  if !cpu.zf { pc = 0x110a0d02; continue; }
  pc = 0x110a0cfb; continue;
 }
 0x110a0cfb => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a0e0d; continue;
 }
 0x110a0d02 => {
  { cpu.sub32(cpu.r32(0x111a88a8u32), cpu.ebp); }
  if cpu.zf { pc = 0x110a0d0f; continue; }
  pc = 0x110a0d0a; continue;
 }
 0x110a0d0a => {
  cpu.push(0x110a0d0f); f_1109eaf0(cpu);
  pc = 0x110a0d0f; continue;
 }
 0x110a0d0f => {
  { let v: u32 = cpu.r32(0x111a8624u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x111a8888u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x111a87f4u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.edx; cpu.w32(0x111a8624u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x111a8888u32, v); }
  if cpu.zf { pc = 0x110a0d82; continue; }
  pc = 0x110a0d33; continue;
 }
 0x110a0d33 => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0d40; continue; }
  pc = 0x110a0d3b; continue;
 }
 0x110a0d3b => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0d50; continue; }
  pc = 0x110a0d40; continue;
 }
 0x110a0d40 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a0d4d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a0d50; continue;
 }
 0x110a0d50 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a0d65); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a0d82; continue; }
  pc = 0x110a0d6c; continue;
 }
 0x110a0d6c => {
  { let v: u32 = cpu.r32(0x111a86ccu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x111a87f4u32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x111a86ccu32, v); }
  pc = 0x110a0e0d; continue;
 }
 0x110a0d82 => {
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a0e09; continue; }
  pc = 0x110a0d98; continue;
 }
 0x110a0d98 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 1u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0db0; continue; }
  pc = 0x110a0dab; continue;
 }
 0x110a0dab => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0dc0; continue; }
  pc = 0x110a0db0; continue;
 }
 0x110a0db0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a0dbd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a0dc0; continue;
 }
 0x110a0dc0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a0dd2); f_110a35c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a0de3); f_11144cc0(cpu);
  { let v: u32 = cpu.r32(0x111a8888u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0x111a8888u32, v); }
  if (cpu.sf == cpu.of) { pc = 0x110a0dfc; continue; }
  pc = 0x110a0df7; continue;
 }
 0x110a0df7 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.ebp = v; }
  pc = 0x110a0e03; continue;
 }
 0x110a0dfc => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0e34; continue; }
  pc = 0x110a0dfe; continue;
 }
 0x110a0dfe => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a0e03; continue;
 }
 0x110a0e03 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x10u32.wrapping_add(cpu.esp))); }
  if (cpu.sf == cpu.of) { pc = 0x110a0d98; continue; }
  pc = 0x110a0e09; continue;
 }
 0x110a0e09 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a0e0b; continue;
 }
 0x110a0e0b => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110a0e0d; continue;
 }
 0x110a0e0d => {
  { cpu.sub32(cpu.edi, cpu.ebp); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  if !cpu.zf { pc = 0x110a0e3c; continue; }
  pc = 0x110a0e14; continue;
 }
 0x110a0e14 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a0e4u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110a0e24); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax & 0xffffe00fu32; cpu.eax = v; }
  pc = 0x110a0ea3; continue;
 }
 0x110a0e34 => {
  { let v: u32 = cpu.edi; cpu.w32(0x111a87f4u32, v); }
  pc = 0x110a0e0b; continue;
 }
 0x110a0e3c => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0e4b; continue; }
  pc = 0x110a0e46; continue;
 }
 0x110a0e46 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0e5b; continue; }
  pc = 0x110a0e4b; continue;
 }
 0x110a0e4b => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a0e58); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a0e5b; continue;
 }
 0x110a0e5b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x111a889cu32); cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0e7a; continue; }
  pc = 0x110a0e75; continue;
 }
 0x110a0e75 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0e8a; continue; }
  pc = 0x110a0e7a; continue;
 }
 0x110a0e7a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a0e87); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a0e8a; continue;
 }
 0x110a0e8a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffe00fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1ffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax | cpu.ecx; cpu.eax = v; }
  pc = 0x110a0ea3; continue;
 }
 0x110a0ea3 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax & 0x1ff0u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a0ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a0ee0); }
 let mut pc: u32 = 0x110a0ee0;
 loop { match pc {
 0x110a0ee0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c40bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a0f05); f_11065c60(cpu);
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x3cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x111555ccu32; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x111555c0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u8 = 0x2u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a0f34; continue; }
  pc = 0x110a0f2f; continue;
 }
 0x110a0f2f => {
  cpu.push(0x110a0f34); f_1109ff70(cpu);
  pc = 0x110a0f34; continue;
 }
 0x110a0f34 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a0f3e); f_1109eb90(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x110a0f6d; continue; }
  pc = 0x110a0f4a; continue;
 }
 0x110a0f4a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1117a0e4u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110a0f5a); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax & 0xffffe00fu32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a0fd8; continue;
 }
 0x110a0f6d => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0f7c; continue; }
  pc = 0x110a0f77; continue;
 }
 0x110a0f77 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0f8c; continue; }
  pc = 0x110a0f7c; continue;
 }
 0x110a0f7c => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a0f89); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a0f8c; continue;
 }
 0x110a0f8c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x111a889cu32); cpu.ebx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0fab; continue; }
  pc = 0x110a0fa6; continue;
 }
 0x110a0fa6 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a0fbb; continue; }
  pc = 0x110a0fab; continue;
 }
 0x110a0fab => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a0fb8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a0fbb; continue;
 }
 0x110a0fbb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffffe00fu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x1ffu32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a0fd8; continue;
 }
 0x110a0fd8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1ff0u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a1010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a1010); }
 let mut pc: u32 = 0x110a1010;
 loop { match pc {
 0x110a1010 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c433u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111555c0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a1067; continue; }
  pc = 0x110a1046; continue;
 }
 0x110a1046 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a1053; continue; }
  pc = 0x110a104c; continue;
 }
 0x110a104c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a1053); cpu.call(t);
  pc = 0x110a1053; continue;
 }
 0x110a1053 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a1061); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a1067; continue;
 }
 0x110a1067 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110a108f; continue; }
  pc = 0x110a106e; continue;
 }
 0x110a106e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a107b; continue; }
  pc = 0x110a1074; continue;
 }
 0x110a1074 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a107b); cpu.call(t);
  pc = 0x110a107b; continue;
 }
 0x110a107b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a1089); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a108f; continue;
 }
 0x110a108f => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x110a10d1; continue; }
  pc = 0x110a109f; continue;
 }
 0x110a109f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x110a10b6; continue; }
  pc = 0x110a10a6; continue;
 }
 0x110a10a6 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edx)), cpu.eax); }
  if !cpu.zf { pc = 0x110a10b0; continue; }
  pc = 0x110a10ab; continue;
 }
 0x110a10ab => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a10ce; continue;
 }
 0x110a10b0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a10b6; continue;
 }
 0x110a10b6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a10ce; continue;
 }
 0x110a10ce => {
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110a10d1; continue;
 }
 0x110a10d1 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a10e0); f_11065c90(cpu);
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
pub fn f_110a1100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a1100); }
 let mut pc: u32 = 0x110a1100;
 loop { match pc {
 0x110a1100 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c4b7u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x170u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110a172b; continue; }
  pc = 0x110a1130; continue;
 }
 0x110a1130 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esi)), cpu.edi); }
  if cpu.zf { pc = 0x110a172b; continue; }
  pc = 0x110a1139; continue;
 }
 0x110a1139 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a114c); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x190u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a116d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x190u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a118f); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a11a9); f_11065c60(cpu);
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a11ba); f_11001880(cpu);
  { let v: u32 = 0x111555d0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a11e3); f_11028f80(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v = 0x11172a40u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x18cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.movs(1, true); }
  { let v: u32 = 0x84u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110a123d); f_1113a5fc(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x110a1343; continue; }
  pc = 0x110a124c; continue;
 }
 0x110a124c => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a12a3; continue; }
  pc = 0x110a1254; continue;
 }
 0x110a1254 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a1271); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x110a12c0; continue;
 }
 0x110a12a3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a12b0); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110a12c0; continue;
 }
 0x110a12c0 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110a12db; continue; }
  pc = 0x110a12d0; continue;
 }
 0x110a12d0 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a12db); f_11028430(cpu);
  pc = 0x110a12db; continue;
 }
 0x110a12db => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a12f4; continue; }
  pc = 0x110a12e7; continue;
 }
 0x110a12e7 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a12f4); f_11028430(cpu);
  pc = 0x110a12f4; continue;
 }
 0x110a12f4 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110a1309); f_110021e0(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110a132b; continue; }
  pc = 0x110a1322; continue;
 }
 0x110a1322 => {
  cpu.push(0x110a1327); f_11006d80(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a132b; continue;
 }
 0x110a132b => {
  { let v = 0x11172a40u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a1336); f_1113a5fc(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x110a124c; continue; }
  pc = 0x110a1343; continue;
 }
 0x110a1343 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110a134a); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u8 = 0x7u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a136a; continue; }
  pc = 0x110a135f; continue;
 }
 0x110a135f => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a1368); f_11028fc0(cpu);
  pc = 0x110a136c; continue;
 }
 0x110a136a => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110a136c; continue;
 }
 0x110a136c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x5u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.edi), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a138f; continue; }
  pc = 0x110a1383; continue;
 }
 0x110a1383 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a138a); f_11028fc0(cpu);
  pc = 0x110a1497; continue;
 }
 0x110a138f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x110a13fd; continue; }
  pc = 0x110a1398; continue;
 }
 0x110a1398 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a13b2); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x8u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a13ec; continue; }
  pc = 0x110a13c5; continue;
 }
 0x110a13c5 => {
  { let v = 0x110a1870u32; cpu.push(v); }
  { let v = 0x110a17b0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x44u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110a13dd); f_11139ec9(cpu);
  { let v: u8 = 0x5u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a148b; continue;
 }
 0x110a13ec => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a148b; continue;
 }
 0x110a13fd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a140b; continue; }
  pc = 0x110a1408; continue;
 }
 0x110a1408 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a140b; continue;
 }
 0x110a140b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a1422); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x9u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a144f; continue; }
  pc = 0x110a1435; continue;
 }
 0x110a1435 => {
  { let v = 0x110a1870u32; cpu.push(v); }
  { let v = 0x110a17b0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x44u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110a144d); f_11139ec9(cpu);
  pc = 0x110a1451; continue;
 }
 0x110a144f => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110a1451; continue;
 }
 0x110a1451 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x188u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a147e; continue; }
  pc = 0x110a1464; continue;
 }
 0x110a1464 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a1466; continue;
 }
 0x110a1466 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  cpu.push(0x110a1473); f_110a36b0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x44u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a1466; continue; }
  pc = 0x110a147e; continue;
 }
 0x110a147e => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110a148b; continue; }
  pc = 0x110a1482; continue;
 }
 0x110a1482 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a148b); cpu.call(t);
  pc = 0x110a148b; continue;
 }
 0x110a148b => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x110a1497; continue;
 }
 0x110a1497 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a16b7; continue; }
  pc = 0x110a14a5; continue;
 }
 0x110a14a5 => {
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a14d3; continue; }
  pc = 0x110a14ae; continue;
 }
 0x110a14ae => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a14ba); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110a15e4; continue;
 }
 0x110a14d3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a152a; continue; }
  pc = 0x110a14db; continue;
 }
 0x110a14db => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a14f8); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a15dc; continue;
 }
 0x110a152a => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110a15e4; continue; }
  pc = 0x110a1536; continue;
 }
 0x110a1536 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a153f); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110a1590; continue; }
  pc = 0x110a154c; continue;
 }
 0x110a154c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110a1590; continue; }
  pc = 0x110a1559; continue;
 }
 0x110a1559 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110a1581; continue; }
  pc = 0x110a156c; continue;
 }
 0x110a156c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a156c; continue; }
  pc = 0x110a1581; continue;
 }
 0x110a1581 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110a15e4; continue;
 }
 0x110a1590 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a15af); f_11116d20(cpu);
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110a15dc; continue;
 }
 0x110a15dc => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x110a15e4; continue;
 }
 0x110a15e4 => {
  { let v = 0x1118fd24u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a15f2); f_110022a0(cpu);
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a15fe); f_110027b0(cpu);
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub8((cpu.eax as u8), 0x5bu8); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a1644; continue; }
  pc = 0x110a160b; continue;
 }
 0x110a160b => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x110a163b; continue; }
  pc = 0x110a160f; continue;
 }
 0x110a160f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x5du8); }
  if cpu.zf { pc = 0x110a1625; continue; }
  pc = 0x110a1615; continue;
 }
 0x110a1615 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a161f); f_110027b0(cpu);
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  if !cpu.zf { pc = 0x110a160f; continue; }
  pc = 0x110a1623; continue;
 }
 0x110a1623 => {
  pc = 0x110a163b; continue;
 }
 0x110a1625 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x110a163b; continue; }
  pc = 0x110a1629; continue;
 }
 0x110a1629 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x5du8); }
  if !cpu.zf { pc = 0x110a163b; continue; }
  pc = 0x110a162e; continue;
 }
 0x110a162e => {
  { let v = 0x5du32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a1639); f_110027b0(cpu);
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  pc = 0x110a163b; continue;
 }
 0x110a163b => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x5bu8); }
  if cpu.zf { pc = 0x110a160b; continue; }
  pc = 0x110a1640; continue;
 }
 0x110a1640 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a1644; continue;
 }
 0x110a1644 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a1698; continue; }
  pc = 0x110a1650; continue;
 }
 0x110a1650 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a165d); f_110a35c0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a1667); f_110021e0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a1689); f_1109e1a0(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  cpu.push(0x110a1696); f_110a32d0(cpu);
  pc = 0x110a16aa; continue;
 }
 0x110a1698 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1117a13cu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a16a7); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a16aa; continue;
 }
 0x110a16aa => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a14a5; continue; }
  pc = 0x110a16b7; continue;
 }
 0x110a16b7 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if (cpu.sf == cpu.of) { pc = 0x110a16d3; continue; }
  pc = 0x110a16c1; continue;
 }
 0x110a16c1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a100u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a16d0); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a16d3; continue;
 }
 0x110a16d3 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x180u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a16e4); f_11028f80(cpu);
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x180u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a16f5); f_110a1870(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x180u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a1706); f_11001840(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x180u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a1717); f_11001840(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x180u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a172b); f_11001840(cpu);
  pc = 0x110a172b; continue;
 }
 0x110a172b => {
  { let v: u32 = cpu.r32(0x178u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x17cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a1750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a1750); }
 let mut pc: u32 = 0x110a1750;
 loop { match pc {
 0x110a1750 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.edi)), cpu.ebx); }
  if cpu.zf { pc = 0x110a17a2; continue; }
  pc = 0x110a175b; continue;
 }
 0x110a175b => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.edi)), cpu.ebx); }
  if cpu.zf { pc = 0x110a17a2; continue; }
  pc = 0x110a1760; continue;
 }
 0x110a1760 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a1771; continue; }
  pc = 0x110a176a; continue;
 }
 0x110a176a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a1771); cpu.call(t);
  pc = 0x110a1771; continue;
 }
 0x110a1771 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110a179e; continue; }
  pc = 0x110a1780; continue;
 }
 0x110a1780 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a178d; continue; }
  pc = 0x110a1786; continue;
 }
 0x110a1786 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a178d); cpu.call(t);
  pc = 0x110a178d; continue;
 }
 0x110a178d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a179b); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110a179e; continue;
 }
 0x110a179e => {
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x110a17a2; continue;
 }
 0x110a17a2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a17b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a17b0); }
 let mut pc: u32 = 0x110a17b0;
 loop { match pc {
 0x110a17b0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c4d8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a17d3); f_11065c60(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a17ef); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x111555d0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x3u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a1820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a1820); }
 let mut pc: u32 = 0x110a1820;
 loop { match pc {
 0x110a1820 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a1837; continue; }
  pc = 0x110a182b; continue;
 }
 0x110a182b => {
  cpu.push(0x110a1830); f_11029750(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a1837 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a1850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a1850); }
 let mut pc: u32 = 0x110a1850;
 loop { match pc {
 0x110a1850 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x110a1864; continue; }
  pc = 0x110a1858; continue;
 }
 0x110a1858 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  cpu.push(0x110a1863); f_110e7760(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a1864 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a1870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a1870); }
 let mut pc: u32 = 0x110a1870;
 loop { match pc {
 0x110a1870 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c4f8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a18c9; continue; }
  pc = 0x110a189d; continue;
 }
 0x110a189d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x110a18c2; continue; }
  pc = 0x110a18a6; continue;
 }
 0x110a18a6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a18c2; continue; }
  pc = 0x110a18aa; continue;
 }
 0x110a18aa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a18b9; continue; }
  pc = 0x110a18b0; continue;
 }
 0x110a18b0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a18b6); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a18b9; continue;
 }
 0x110a18b9 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a18bf); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a18c2; continue;
 }
 0x110a18c2 => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x110a18c9; continue;
 }
 0x110a18c9 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a18d8); f_11065c90(cpu);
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
pub fn f_110a18f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a18f0); }
 let mut pc: u32 = 0x110a18f0;
 loop { match pc {
 0x110a18f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x1114c531u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x40cu32); cpu.esp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a1920); f_1113a0af(cpu);
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110a1a3e; continue; }
  pc = 0x110a193a; continue;
 }
 0x110a193a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110a19ac; continue; }
  pc = 0x110a193d; continue;
 }
 0x110a193d => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a1949); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x41cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a1b4u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110a1969); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x418u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a1ad1; continue; }
  pc = 0x110a1983; continue;
 }
 0x110a1983 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a1ad1; continue; }
  pc = 0x110a1998; continue;
 }
 0x110a1998 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a1ad1; continue; }
  pc = 0x110a19a0; continue;
 }
 0x110a19a0 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a19a7); f_1100a5a0(cpu);
  pc = 0x110a1ac8; continue;
 }
 0x110a19ac => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a19b4); f_110a1850(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x1117a1a8u32; cpu.edi = v; }
  if cpu.zf { pc = 0x110a19c6; continue; }
  pc = 0x110a19bd; continue;
 }
 0x110a19bd => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a19c4); f_110e8320(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110a19c6; continue;
 }
 0x110a19c6 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a19d2); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0x420u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 13u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1117a194u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110a19fa); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x41cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x110a1ad1; continue; }
  pc = 0x110a1a15; continue;
 }
 0x110a1a15 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a1ad1; continue; }
  pc = 0x110a1a2a; continue;
 }
 0x110a1a2a => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a1ad1; continue; }
  pc = 0x110a1a32; continue;
 }
 0x110a1a32 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a1a39); f_1100a5a0(cpu);
  pc = 0x110a1ac8; continue;
 }
 0x110a1a3e => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a1a4a); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x41cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a178u32; cpu.push(v); }
  cpu.push(0x110a1a6b); f_110a2db0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11197128u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xb92143fbu32; cpu.eax = v; }
  { let v = cpu.ecx; cpu.imul32(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 9u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 31u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196a48u32); cpu.push(0x110a1a8e); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x418u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a1ad1; continue; }
  pc = 0x110a1aa4; continue;
 }
 0x110a1aa4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a1ad1; continue; }
  pc = 0x110a1ab5; continue;
 }
 0x110a1ab5 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a1ad1; continue; }
  pc = 0x110a1ab9; continue;
 }
 0x110a1ab9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a1ac8; continue; }
  pc = 0x110a1abf; continue;
 }
 0x110a1abf => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a1ac5); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a1ac8; continue;
 }
 0x110a1ac8 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a1ace); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a1ad1; continue;
 }
 0x110a1ad1 => {
  { let v: u32 = cpu.r32(0x410u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x418u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a1af0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a1af0); }
 let mut pc: u32 = 0x110a1af0;
 loop { match pc {
 0x110a1af0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110a1b39; continue; }
  pc = 0x110a1b00; continue;
 }
 0x110a1b00 => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a1b39; continue; }
  pc = 0x110a1b05; continue;
 }
 0x110a1b05 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110a1b39; continue; }
  pc = 0x110a1b0c; continue;
 }
 0x110a1b0c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a1b14; continue; }
  pc = 0x110a1b10; continue;
 }
 0x110a1b10 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a1b24; continue; }
  pc = 0x110a1b14; continue;
 }
 0x110a1b14 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a1b21); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110a1b24; continue;
 }
 0x110a1b24 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110a1b33); f_1109e150(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a1b39 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a1b45); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a1b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a1b50); }
 let mut pc: u32 = 0x110a1b50;
 loop { match pc {
 0x110a1b50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c5a9u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x84u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a1b84); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x9cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a1b9d); f_11065c60(cpu);
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a1bae); f_11001880(cpu);
  { let v: u32 = cpu.ebp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11153254u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x3u16; cpu.w16(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x7fffu16; cpu.w16(0x26u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.ebx)), cpu.ebp); }
  if !cpu.zf { pc = 0x110a1c2f; continue; }
  pc = 0x110a1bec; continue;
 }
 0x110a1bec => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a1bf8); f_1100fc50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x110a1c14); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x2u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a1c2f; continue; }
  pc = 0x110a1c2a; continue;
 }
 0x110a1c2a => {
  cpu.push(0x110a1c2f); f_11006d80(cpu);
  pc = 0x110a1c2f; continue;
 }
 0x110a1c2f => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a1c3b); f_1102e450(cpu);
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if !cpu.zf { pc = 0x110a1d40; continue; }
  pc = 0x110a1c45; continue;
 }
 0x110a1c45 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x110a1c5f; continue; }
  pc = 0x110a1c4c; continue;
 }
 0x110a1c4c => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a1c53); f_11028fc0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a1c59); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a1c5f; continue;
 }
 0x110a1c5f => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a1c6d); f_110a0ee0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110a1cf8; continue; }
  pc = 0x110a1c8a; continue;
 }
 0x110a1c8a => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110a1c91); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u8 = 0x5u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a1cb8; continue; }
  pc = 0x110a1ca6; continue;
 }
 0x110a1ca6 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x110a1cb4); f_11028fc0(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  pc = 0x110a1cba; continue;
 }
 0x110a1cb8 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110a1cba; continue;
 }
 0x110a1cba => {
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a1cd1); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a1cf6; continue; }
  pc = 0x110a1cde; continue;
 }
 0x110a1cde => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110a1ce4); f_110288a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a1ced); f_110287d0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.r32(0x4u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf != cpu.of) { pc = 0x110a1cde; continue; }
  pc = 0x110a1cf6; continue;
 }
 0x110a1cf6 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110a1cf8; continue;
 }
 0x110a1cf8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = cpu.r16(0x2cu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x2cu32.wrapping_add(cpu.edi), v); }
  { let v: u16 = cpu.r16(0x2eu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x2eu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a1d23); f_11006e90(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a1d40); f_110a1010(cpu);
  pc = 0x110a1d40; continue;
 }
 0x110a1d40 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a1d4d); f_1102e400(cpu);
  { let v: u32 = 0x28u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a1d58); f_1102dec0(cpu);
  { let v: u32 = 0x2cu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a1d63); f_1102de80(cpu);
  { let v: u32 = 0x2eu32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a1d6e); f_1102de80(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a1d79); f_1102e130(cpu);
  { let v: u32 = 0x40u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a1d84); f_1102dec0(cpu);
  { let v: u32 = 0x44u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a1d8f); f_1102dec0(cpu);
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.ebx)), cpu.ebp); }
  if !cpu.zf { pc = 0x110a1da8; continue; }
  pc = 0x110a1d94; continue;
 }
 0x110a1d94 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x110a1da1; continue; }
  pc = 0x110a1d9b; continue;
 }
 0x110a1d9b => {
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a1da8; continue;
 }
 0x110a1da1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a1da8; continue;
 }
 0x110a1da8 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a1db4); f_1102dec0(cpu);
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if !cpu.zf { pc = 0x110a1f25; continue; }
  pc = 0x110a1dbe; continue;
 }
 0x110a1dbe => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), cpu.ebp); }
  if cpu.zf { pc = 0x110a1f25; continue; }
  pc = 0x110a1dc8; continue;
 }
 0x110a1dc8 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110a1dcf); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u8 = 0x6u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a1def; continue; }
  pc = 0x110a1de4; continue;
 }
 0x110a1de4 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a1ded); f_11028fc0(cpu);
  pc = 0x110a1df1; continue;
 }
 0x110a1def => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110a1df1; continue;
 }
 0x110a1df1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a1e10; continue; }
  pc = 0x110a1e04; continue;
 }
 0x110a1e04 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a1e0b); f_11028fc0(cpu);
  pc = 0x110a1f25; continue;
 }
 0x110a1e10 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a1e87; continue; }
  pc = 0x110a1e1d; continue;
 }
 0x110a1e1d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a1e33); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x7u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a1e76; continue; }
  pc = 0x110a1e46; continue;
 }
 0x110a1e46 => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110a1e5e); f_11139ec9(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a1f23; continue;
 }
 0x110a1e76 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a1f23; continue;
 }
 0x110a1e87 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a1e95; continue; }
  pc = 0x110a1e92; continue;
 }
 0x110a1e92 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a1e95; continue;
 }
 0x110a1e95 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebp.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110a1ea9); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x8u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a1ed8; continue; }
  pc = 0x110a1ebc; continue;
 }
 0x110a1ebc => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110a1ed4); f_11139ec9(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x110a1eda; continue;
 }
 0x110a1ed8 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a1eda; continue;
 }
 0x110a1eda => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a1f0d; continue; }
  pc = 0x110a1eed; continue;
 }
 0x110a1eed => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110a1eef; continue;
 }
 0x110a1eef => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110a1f02); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a1eef; continue; }
  pc = 0x110a1f0d; continue;
 }
 0x110a1f0d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a1f1c; continue; }
  pc = 0x110a1f15; continue;
 }
 0x110a1f15 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a1f1c); cpu.call(t);
  pc = 0x110a1f1c; continue;
 }
 0x110a1f1c => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110a1f23; continue;
 }
 0x110a1f23 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110a1f25; continue;
 }
 0x110a1f25 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110a1f70; continue; }
  pc = 0x110a1f32; continue;
 }
 0x110a1f32 => {
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.ebx)), cpu.ebp); }
  if !cpu.zf { pc = 0x110a1f4a; continue; }
  pc = 0x110a1f37; continue;
 }
 0x110a1f37 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a1f40); f_110288a0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a1f4a); f_11028e20(cpu);
  pc = 0x110a1f4a; continue;
 }
 0x110a1f4a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a1f54); f_1109d530(cpu);
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if !cpu.zf { pc = 0x110a1f67; continue; }
  pc = 0x110a1f5a; continue;
 }
 0x110a1f5a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a1f67); f_110287d0(cpu);
  pc = 0x110a1f67; continue;
 }
 0x110a1f67 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a1f32; continue; }
  pc = 0x110a1f70; continue;
 }
 0x110a1f70 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a1f81); f_11006f10(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x9cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a1f95); f_11001840(cpu);
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x90u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a1fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a1fb0); }
 let mut pc: u32 = 0x110a1fb0;
 loop { match pc {
 0x110a1fb0 => {
  cpu.push(0x110a1fb5); f_110a1fc0(cpu);
  pc = 0x110a1ff0; continue;
 }
 0x110a1ff0 => {
  { let v = 0x110a2000u32; cpu.push(v); }
  cpu.push(0x110a1ffa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a1fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a1fc0); }
 let mut pc: u32 = 0x110a1fc0;
 loop { match pc {
 0x110a1fc0 => {
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x110a2020u32; cpu.push(v); }
  { let v = 0x11179c38u32; cpu.push(v); }
  { let v = 0x1116ee5cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111702ecu32; cpu.push(v); }
  { let v: u32 = 0x111a87f8u32; cpu.ecx = v; }
  cpu.push(0x110a1fe2); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2000); }
 let mut pc: u32 = 0x110a2000;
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
 0x110a2000 => {
  { let v: u8 = cpu.r8(0x111a8621u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a201e; continue; }
  pc = 0x110a200c; continue;
 }
 0x110a200c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8621u32, v); }
  { let v: u32 = 0x111a87f8u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a201e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2020); }
 let mut pc: u32 = 0x110a2020;
 loop { match pc {
 0x110a2020 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c5cbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x110a203e); f_11065bd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a2060; continue; }
  pc = 0x110a2051; continue;
 }
 0x110a2051 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a2058); f_11065c60(cpu);
  { let v: u32 = 0x11154038u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x110a2060; continue;
 }
 0x110a2060 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2070); }
 let mut pc: u32 = 0x110a2070;
 loop { match pc {
 0x110a2070 => {
  { let v: u32 = 0x111a87f8u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2080); }
 let mut pc: u32 = 0x110a2080;
 loop { match pc {
 0x110a2080 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a208b; continue; }
  pc = 0x110a2084; continue;
 }
 0x110a2084 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a208b); cpu.call(t);
  pc = 0x110a208b; continue;
 }
 0x110a208b => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2090); }
 let mut pc: u32 = 0x110a2090;
 loop { match pc {
 0x110a2090 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  cpu.push(0x110a209e); f_11012640(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a20b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a20b0); }
 let mut pc: u32 = 0x110a20b0;
 loop { match pc {
 0x110a20b0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c5e8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a20d5); cpu.call(t);
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x110a20fe; continue; }
  pc = 0x110a20d9; continue;
 }
 0x110a20d9 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x18u32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x110a20fe; continue; }
  pc = 0x110a20de; continue;
 }
 0x110a20de => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))), 0x0u32); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a20fe => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a210a); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  cpu.push(0x110a211d); f_11065e40(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1117a1d4u32; cpu.push(v); }
  { let v = 0x1117a1c8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a212f); f_11065cf0(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a216f; continue; }
  pc = 0x110a2142; continue;
 }
 0x110a2142 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a216f; continue; }
  pc = 0x110a2153; continue;
 }
 0x110a2153 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a216f; continue; }
  pc = 0x110a2157; continue;
 }
 0x110a2157 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a2166; continue; }
  pc = 0x110a215d; continue;
 }
 0x110a215d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a2163); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a2166; continue;
 }
 0x110a2166 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a216c); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a216f; continue;
 }
 0x110a216f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2190); }
 let mut pc: u32 = 0x110a2190;
 loop { match pc {
 0x110a2190 => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  if cpu.zf { pc = 0x110a21d8; continue; }
  pc = 0x110a21a8; continue;
 }
 0x110a21a8 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a21bb); f_110a3270(cpu);
  cpu.push(0x110a21c0); f_110a35f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a21cc; continue; }
  pc = 0x110a21c7; continue;
 }
 0x110a21c7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if cpu.zf { pc = 0x110a21e0; continue; }
  pc = 0x110a21cc; continue;
 }
 0x110a21cc => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x110a21a8; continue; }
  pc = 0x110a21d8; continue;
 }
 0x110a21d8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a21e0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a21f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a21f0); }
 let mut pc: u32 = 0x110a21f0;
 loop { match pc {
 0x110a21f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c628u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x111a8878u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x54u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  if cpu.zf { pc = 0x110a2698; continue; }
  pc = 0x110a221b; continue;
 }
 0x110a221b => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x3u8); }
  if cpu.zf { pc = 0x110a227d; continue; }
  pc = 0x110a2225; continue;
 }
 0x110a2225 => {
  { let v: u32 = 0x74u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a2231); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a364u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a224b); cpu.call(t);
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a227d; continue; }
  pc = 0x110a2261; continue;
 }
 0x110a2261 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a227d; continue; }
  pc = 0x110a2272; continue;
 }
 0x110a2272 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a227d; continue; }
  pc = 0x110a2276; continue;
 }
 0x110a2276 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a227d); f_11007780(cpu);
  pc = 0x110a227d; continue;
 }
 0x110a227d => {
  { let v: u32 = cpu.r32(0x111a8880u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a22a3; continue; }
  pc = 0x110a228a; continue;
 }
 0x110a228a => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a229a; continue; }
  pc = 0x110a2291; continue;
 }
 0x110a2291 => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a229a); f_11006e90(cpu);
  pc = 0x110a229a; continue;
 }
 0x110a229a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a22a0); f_1109f0f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a22a3; continue;
 }
 0x110a22a3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a22ac); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.r32(0x18u32.wrapping_add(cpu.ebx))); }
  if (cpu.sf != cpu.of) { pc = 0x110a22ce; continue; }
  pc = 0x110a22b3; continue;
 }
 0x110a22b3 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a22ba); f_11065e40(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a30cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a22c6); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a2698; continue;
 }
 0x110a22ce => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebp.wrapping_mul(4))), 0x0u32); }
  if cpu.zf { pc = 0x110a261d; continue; }
  pc = 0x110a22db; continue;
 }
 0x110a22db => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x111a888cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110a23d8; continue; }
  pc = 0x110a22fc; continue;
 }
 0x110a22fc => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xcu32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x110a23c8; continue; }
  pc = 0x110a230a; continue;
 }
 0x110a230a => {
  { cpu.and8((cpu.eax as u8), 0x30u8); }
  if !cpu.zf { pc = 0x110a235c; continue; }
  pc = 0x110a230e; continue;
 }
 0x110a230e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a2314); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11195238u32; cpu.push(v); }
  cpu.push(0x110a231f); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a258a; continue; }
  pc = 0x110a232a; continue;
 }
 0x110a232a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0xb92143fbu32; cpu.eax = v; }
  { let v = cpu.edi; cpu.imul32(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v = 0x1117a2dcu32; cpu.push(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 9u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 31u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196a48u32); cpu.push(0x110a2354); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a258a; continue;
 }
 0x110a235c => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x110a23c8; continue; }
  pc = 0x110a2360; continue;
 }
 0x110a2360 => {
  { let v: u32 = cpu.r32(0x111a53f8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a23c8; continue; }
  pc = 0x110a236d; continue;
 }
 0x110a236d => {
  { let v: u32 = cpu.r32(0x111a544cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a23c8; continue; }
  pc = 0x110a237a; continue;
 }
 0x110a237a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a2380); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11195238u32; cpu.push(v); }
  cpu.push(0x110a238b); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a258a; continue; }
  pc = 0x110a2396; continue;
 }
 0x110a2396 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0xb92143fbu32; cpu.eax = v; }
  { let v = cpu.edi; cpu.imul32(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v = 0x1117a28cu32; cpu.push(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 9u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196a48u32); cpu.push(0x110a23c0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a258a; continue;
 }
 0x110a23c8 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a23d3); cpu.call(t);
  pc = 0x110a258a; continue;
 }
 0x110a23d8 => {
  let t = cpu.r32(0x111969e8u32); cpu.push(0x110a23de); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xcu32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x110a24a7; continue; }
  pc = 0x110a23f3; continue;
 }
 0x110a23f3 => {
  { cpu.and8((cpu.eax as u8), 0x30u8); }
  if !cpu.zf { pc = 0x110a2442; continue; }
  pc = 0x110a23f7; continue;
 }
 0x110a23f7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a23fd); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11195238u32; cpu.push(v); }
  cpu.push(0x110a2408); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a24b2; continue; }
  pc = 0x110a2413; continue;
 }
 0x110a2413 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ebp = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0xb92143fbu32; cpu.eax = v; }
  { let v = cpu.ecx; cpu.imul32(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = 0x1117a2dcu32; cpu.push(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 9u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 31u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196a48u32); cpu.push(0x110a243d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a24b2; continue;
 }
 0x110a2442 => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x110a24a7; continue; }
  pc = 0x110a2446; continue;
 }
 0x110a2446 => {
  { let v: u32 = cpu.r32(0x111a53f8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a24a7; continue; }
  pc = 0x110a2453; continue;
 }
 0x110a2453 => {
  { let v: u32 = cpu.r32(0x111a544cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a24a7; continue; }
  pc = 0x110a2460; continue;
 }
 0x110a2460 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a2466); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11195238u32; cpu.push(v); }
  cpu.push(0x110a2471); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a24b2; continue; }
  pc = 0x110a2478; continue;
 }
 0x110a2478 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ebp = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0xb92143fbu32; cpu.eax = v; }
  { let v = cpu.ecx; cpu.imul32(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = 0x1117a28cu32; cpu.push(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 9u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196a48u32); cpu.push(0x110a24a2); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a24b2; continue;
 }
 0x110a24a7 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a24b2); cpu.call(t);
  pc = 0x110a24b2; continue;
 }
 0x110a24b2 => {
  let t = cpu.r32(0x111969e8u32); cpu.push(0x110a24b8); cpu.call(t);
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x111a888cu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ebp, cpu.r32(0x20u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf != cpu.of) { pc = 0x110a258a; continue; }
  pc = 0x110a24cf; continue;
 }
 0x110a24cf => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a24d9); f_110a0530(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x111a8758u32); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  { let v: u32 = 0x1u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a250a; continue; }
  pc = 0x110a24ee; continue;
 }
 0x110a24ee => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a24f4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11195238u32; cpu.push(v); }
  cpu.push(0x110a24ff); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a250a; continue; }
  pc = 0x110a2506; continue;
 }
 0x110a2506 => {
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x110a250c; continue;
 }
 0x110a250a => {
  { let v: u8 = (cpu.ebx as u8) ^ (cpu.ebx as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x110a250c; continue;
 }
 0x110a250c => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a251d); f_110a1010(cpu);
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x110a2533; continue; }
  pc = 0x110a2521; continue;
 }
 0x110a2521 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1117a284u32; cpu.push(v); }
  let t = cpu.r32(0x111969e0u32); cpu.push(0x110a2530); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a2533; continue;
 }
 0x110a2533 => {
  { let v: u32 = 0x74u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a253f); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a278u32; cpu.push(v); }
  let t = cpu.r32(0x111969e0u32); cpu.push(0x110a2558); cpu.call(t);
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a258a; continue; }
  pc = 0x110a256e; continue;
 }
 0x110a256e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a258a; continue; }
  pc = 0x110a257f; continue;
 }
 0x110a257f => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a258a; continue; }
  pc = 0x110a2583; continue;
 }
 0x110a2583 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a258a); f_11007780(cpu);
  pc = 0x110a258a; continue;
 }
 0x110a258a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x3u8); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x110a25b5; continue; }
  pc = 0x110a259e; continue;
 }
 0x110a259e => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a2616; continue; }
  pc = 0x110a25a2; continue;
 }
 0x110a25a2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a25ab); cpu.call(t);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x110a269a; continue;
 }
 0x110a25b5 => {
  { let v: u32 = 0x74u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a25c1); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a234u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a25db); cpu.call(t);
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a2616; continue; }
  pc = 0x110a25f1; continue;
 }
 0x110a25f1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a2616; continue; }
  pc = 0x110a2602; continue;
 }
 0x110a2602 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a2616; continue; }
  pc = 0x110a2606; continue;
 }
 0x110a2606 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a260d); f_1100a5a0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a2613); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a2616; continue;
 }
 0x110a2616 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x110a269a; continue;
 }
 0x110a261d => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x3u8); }
  if !cpu.zf { pc = 0x110a2632; continue; }
  pc = 0x110a2623; continue;
 }
 0x110a2623 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a2698; continue; }
  pc = 0x110a2627; continue;
 }
 0x110a2627 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a2630); cpu.call(t);
  pc = 0x110a2698; continue;
 }
 0x110a2632 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a263e); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a234u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a2658); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a2698; continue; }
  pc = 0x110a266b; continue;
 }
 0x110a266b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a2698; continue; }
  pc = 0x110a267c; continue;
 }
 0x110a267c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a2698; continue; }
  pc = 0x110a2680; continue;
 }
 0x110a2680 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a268f; continue; }
  pc = 0x110a2686; continue;
 }
 0x110a2686 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a268c); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a268f; continue;
 }
 0x110a268f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a2695); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a2698; continue;
 }
 0x110a2698 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a269a; continue;
 }
 0x110a269a => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x60u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a26b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a26b0); }
 let mut pc: u32 = 0x110a26b0;
 loop { match pc {
 0x110a26b0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c648u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a2788; continue; }
  pc = 0x110a26d7; continue;
 }
 0x110a26d7 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ecx)), 0x3u8); }
  if !cpu.zf { pc = 0x110a2704; continue; }
  pc = 0x110a26e1; continue;
 }
 0x110a26e1 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a28d9; continue; }
  pc = 0x110a26e9; continue;
 }
 0x110a26e9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a26f0); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x110a2704 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a270e); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a398u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a2728); cpu.call(t);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a28d9; continue; }
  pc = 0x110a273f; continue;
 }
 0x110a273f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a28d9; continue; }
  pc = 0x110a2754; continue;
 }
 0x110a2754 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a28d9; continue; }
  pc = 0x110a275c; continue;
 }
 0x110a275c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a276b; continue; }
  pc = 0x110a2762; continue;
 }
 0x110a2762 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a2768); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a276b; continue;
 }
 0x110a276b => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a2771); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x110a2788 => {
  { let v: u8 = cpu.r8(0x111a8878u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x110a28d9; continue; }
  pc = 0x110a2795; continue;
 }
 0x110a2795 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a27a2); cpu.call(t);
  { cpu.sub32(cpu.ebp, cpu.r32(0x18u32.wrapping_add(cpu.eax))); }
  if (cpu.sf != cpu.of) { pc = 0x110a27d1; continue; }
  pc = 0x110a27a7; continue;
 }
 0x110a27a7 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a27ae); f_11065e40(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1117a30cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a27ba); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x110a27d1 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(4))), 0x0u32); }
  if !cpu.zf { pc = 0x110a27ff; continue; }
  pc = 0x110a27da; continue;
 }
 0x110a27da => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a28d9; continue; }
  pc = 0x110a27e2; continue;
 }
 0x110a27e2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a27eb); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x110a27ff => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110a288c; continue; }
  pc = 0x110a2821; continue;
 }
 0x110a2821 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a2858; continue; }
  pc = 0x110a2825; continue;
 }
 0x110a2825 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x110a2840; continue; }
  pc = 0x110a282c; continue;
 }
 0x110a282c => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edx)), cpu.eax); }
  if !cpu.zf { pc = 0x110a283a; continue; }
  pc = 0x110a2831; continue;
 }
 0x110a2831 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a2858; continue;
 }
 0x110a283a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a2840; continue;
 }
 0x110a2840 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a2858; continue;
 }
 0x110a2858 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x110a288c; continue; }
  pc = 0x110a285f; continue;
 }
 0x110a285f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110a2871; continue; }
  pc = 0x110a2866; continue;
 }
 0x110a2866 => {
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a288c; continue;
 }
 0x110a2871 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a288c; continue;
 }
 0x110a288c => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x110a28c1; continue; }
  pc = 0x110a28ad; continue;
 }
 0x110a28ad => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x40u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110a28c1; continue; }
  pc = 0x110a28ba; continue;
 }
 0x110a28ba => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x110a28ad; continue; }
  pc = 0x110a28c1; continue;
 }
 0x110a28c1 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x111a8890u32)); cpu.w32(0x111a8890u32, v); }
  pc = 0x110a28d9; continue;
 }
 0x110a28d9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a28f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a28f0); }
 let mut pc: u32 = 0x110a28f0;
 loop { match pc {
 0x110a28f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x110a2915; continue; }
  pc = 0x110a2904; continue;
 }
 0x110a2904 => {
  { cpu.sub32(cpu.r32(0x3cu32.wrapping_add(cpu.edx)), cpu.ecx); }
  if !cpu.zf { pc = 0x110a290e; continue; }
  pc = 0x110a2909; continue;
 }
 0x110a2909 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edx)), cpu.esi); }
  if cpu.zf { pc = 0x110a291b; continue; }
  pc = 0x110a290e; continue;
 }
 0x110a290e => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x110a2904; continue; }
  pc = 0x110a2915; continue;
 }
 0x110a2915 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x110a291b => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x40u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x110a2946; continue; }
  pc = 0x110a2932; continue;
 }
 0x110a2932 => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x40u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110a2946; continue; }
  pc = 0x110a293f; continue;
 }
 0x110a293f => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if !cpu.zf { pc = 0x110a2932; continue; }
  pc = 0x110a2946; continue;
 }
 0x110a2946 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2980); }
 let mut pc: u32 = 0x110a2980;
 loop { match pc {
 0x110a2980 => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x110a29e2; continue; }
  pc = 0x110a2997; continue;
 }
 0x110a2997 => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x110a2998; continue;
 }
 0x110a2998 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110a29d6; continue; }
  pc = 0x110a29a2; continue;
 }
 0x110a29a2 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if !cpu.zf { pc = 0x110a29d6; continue; }
  pc = 0x110a29a7; continue;
 }
 0x110a29a7 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x111a8890u32); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x111a8890u32, v); }
  if cpu.zf { pc = 0x110a29d6; continue; }
  pc = 0x110a29cf; continue;
 }
 0x110a29cf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a29d6); cpu.call(t);
  pc = 0x110a29d6; continue;
 }
 0x110a29d6 => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x110a2998; continue; }
  pc = 0x110a29e1; continue;
 }
 0x110a29e1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x110a29e2; continue;
 }
 0x110a29e2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a29f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a29f0); }
 let mut pc: u32 = 0x110a29f0;
 loop { match pc {
 0x110a29f0 => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x110a2a50; continue; }
  pc = 0x110a29ff; continue;
 }
 0x110a29ff => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x110a2a05; continue;
 }
 0x110a2a05 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110a2a43; continue; }
  pc = 0x110a2a0f; continue;
 }
 0x110a2a0f => {
  { cpu.and32(cpu.r32(0x44u32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a2a43; continue; }
  pc = 0x110a2a14; continue;
 }
 0x110a2a14 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x111a8890u32); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x111a8890u32, v); }
  if cpu.zf { pc = 0x110a2a43; continue; }
  pc = 0x110a2a3c; continue;
 }
 0x110a2a3c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a2a43); cpu.call(t);
  pc = 0x110a2a43; continue;
 }
 0x110a2a43 => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x110a2a05; continue; }
  pc = 0x110a2a4e; continue;
 }
 0x110a2a4e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x110a2a50; continue;
 }
 0x110a2a50 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2a60); }
 let mut pc: u32 = 0x110a2a60;
 loop { match pc {
 0x110a2a60 => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x110a2ab5; continue; }
  pc = 0x110a2a6f; continue;
 }
 0x110a2a6f => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x110a2a70; continue;
 }
 0x110a2a70 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110a2aa9; continue; }
  pc = 0x110a2a7a; continue;
 }
 0x110a2a7a => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x111a8890u32); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x111a8890u32, v); }
  if cpu.zf { pc = 0x110a2aa9; continue; }
  pc = 0x110a2aa2; continue;
 }
 0x110a2aa2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a2aa9); cpu.call(t);
  pc = 0x110a2aa9; continue;
 }
 0x110a2aa9 => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x110a2a70; continue; }
  pc = 0x110a2ab4; continue;
 }
 0x110a2ab4 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x110a2ab5; continue;
 }
 0x110a2ab5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2ac0); }
 let mut pc: u32 = 0x110a2ac0;
 loop { match pc {
 0x110a2ac0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf64(0x11153e58u32); cpu.set_st(0, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if cpu.zf { pc = 0x110a2b62; continue; }
  pc = 0x110a2ae5; continue;
 }
 0x110a2ae5 => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x110a2b62; continue; }
  pc = 0x110a2af6; continue;
 }
 0x110a2af6 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a2aff; continue; }
  pc = 0x110a2afa; continue;
 }
 0x110a2afa => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  pc = 0x110a2b5e; continue;
 }
 0x110a2aff => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x111a8890u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x111a8890u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110a2b50); f_110a21f0(cpu);
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  pc = 0x110a2b5e; continue;
 }
 0x110a2b5e => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.zf { pc = 0x110a2ae5; continue; }
  pc = 0x110a2b62; continue;
 }
 0x110a2b62 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2b70); }
 let mut pc: u32 = 0x110a2b70;
 loop { match pc {
 0x110a2b70 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c668u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11154038u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x111a8878u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x110a2ba9; continue; }
  pc = 0x110a2ba4; continue;
 }
 0x110a2ba4 => {
  cpu.push(0x110a2ba9); f_110a2a60(cpu);
  pc = 0x110a2ba9; continue;
 }
 0x110a2ba9 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a2bb8); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2bd0); }
 let mut pc: u32 = 0x110a2bd0;
 loop { match pc {
 0x110a2bd0 => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a2be1; continue; }
  pc = 0x110a2bdc; continue;
 }
 0x110a2bdc => {
  { cpu.sub32(cpu.r32(0x4cu32.wrapping_add(cpu.eax)), cpu.eax); }
  if cpu.zf { pc = 0x110a2c13; continue; }
  pc = 0x110a2be1; continue;
 }
 0x110a2be1 => {
  { let v: u32 = cpu.r32(0x111a8890u32); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x111a8890u32, v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x110a2bd0; continue; }
  pc = 0x110a2c0a; continue;
 }
 0x110a2c0a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a2c11); cpu.call(t);
  pc = 0x110a2bd0; continue;
 }
 0x110a2c13 => {
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a2c24; continue; }
  pc = 0x110a2c1f; continue;
 }
 0x110a2c1f => {
  { cpu.sub32(cpu.r32(0x4cu32.wrapping_add(cpu.eax)), cpu.eax); }
  if cpu.zf { pc = 0x110a2c49; continue; }
  pc = 0x110a2c24; continue;
 }
 0x110a2c24 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x110a2c13; continue; }
  pc = 0x110a2c40; continue;
 }
 0x110a2c40 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a2c47); cpu.call(t);
  pc = 0x110a2c13; continue;
 }
 0x110a2c49 => {
  { let v: u32 = 0x0u32; cpu.w32(0x111a8890u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2c60); }
 let mut pc: u32 = 0x110a2c60;
 loop { match pc {
 0x110a2c60 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf64(0x11153e58u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x111a887cu32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a2c7e; continue;
 }
 0x110a2c7e => {
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x110a2c8f; continue; }
  pc = 0x110a2c8a; continue;
 }
 0x110a2c8a => {
  { cpu.sub32(cpu.r32(0x4cu32.wrapping_add(cpu.eax)), cpu.eax); }
  if cpu.zf { pc = 0x110a2d02; continue; }
  pc = 0x110a2c8f; continue;
 }
 0x110a2c8f => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x110a2d02; continue; }
  pc = 0x110a2ca0; continue;
 }
 0x110a2ca0 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x111a8890u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x111a8890u32, v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11179c30u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110a2cef); f_110a21f0(cpu);
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a2c7e; continue; }
  pc = 0x110a2cf4; continue;
 }
 0x110a2cf4 => {
  { let v = 0x1117a430u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x110a2cff); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a2d02; continue;
 }
 0x110a2d02 => {
  { let v: u32 = cpu.r32(0x111a86c8u32); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a2d71; continue; }
  pc = 0x110a2d12; continue;
 }
 0x110a2d12 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x110a2d4d; continue; }
  pc = 0x110a2d17; continue;
 }
 0x110a2d17 => {
  { let v = (cpu.r32(0x111a8888u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x111a86ccu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x111a8888u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x111a8624u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0) / (cpu.r32(0x111a8624u32) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1117a3fcu32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x110a2d48); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a2d4d => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x110a2d71; continue; }
  pc = 0x110a2d52; continue;
 }
 0x110a2d52 => {
  { let v: u32 = cpu.r32(0x111a8894u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x111a8890u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1117a3d0u32; cpu.push(v); }
  let t = cpu.r32(0x111969d8u32); cpu.push(0x110a2d6e); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x110a2d71; continue;
 }
 0x110a2d71 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2d80); }
 let mut pc: u32 = 0x110a2d80;
 loop { match pc {
 0x110a2d80 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a2d9e; continue; }
  pc = 0x110a2d88; continue;
 }
 0x110a2d88 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx & 0x1fffu32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 13u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a2d9e => {
  { let v: u32 = cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.ecx)), 0x1fffu32); cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2db0); }
 let mut pc: u32 = 0x110a2db0;
 loop { match pc {
 0x110a2db0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xcu32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x110a2ddf; continue; }
  pc = 0x110a2dbd; continue;
 }
 0x110a2dbd => {
  { let v: u32 = cpu.r32(0x111a53c8u32); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 13u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x110a2ddf; continue; }
  pc = 0x110a2dca; continue;
 }
 0x110a2dca => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11197128u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a2ddf => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2df0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2df0); }
 let mut pc: u32 = 0x110a2df0;
 loop { match pc {
 0x110a2df0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x2000u32; cpu.ebp = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x110a2e41; continue; }
  pc = 0x110a2e0e; continue;
 }
 0x110a2e0e => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a2e17); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11195238u32; cpu.push(v); }
  cpu.push(0x110a2e22); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a2e31; continue; }
  pc = 0x110a2e29; continue;
 }
 0x110a2e29 => {
  { cpu.and32(cpu.r32(0x160u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110a2e35; continue; }
  pc = 0x110a2e31; continue;
 }
 0x110a2e31 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a2e35; continue;
 }
 0x110a2e35 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x110a2e0e; continue; }
  pc = 0x110a2e41; continue;
 }
 0x110a2e41 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a2e51); f_1102dec0(cpu);
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x110a2eaa; continue; }
  pc = 0x110a2e5d; continue;
 }
 0x110a2e5d => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a2e66); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11195238u32; cpu.push(v); }
  cpu.push(0x110a2e71); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a2e80; continue; }
  pc = 0x110a2e78; continue;
 }
 0x110a2e78 => {
  { cpu.and32(cpu.r32(0x160u32.wrapping_add(cpu.edi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110a2e9e; continue; }
  pc = 0x110a2e80; continue;
 }
 0x110a2e80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a2e88); f_1102e2c0(cpu);
  { let v: u32 = 0x40u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a2e93); f_1102dec0(cpu);
  { let v: u32 = 0x44u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a2e9e); f_1102dec0(cpu);
  pc = 0x110a2e9e; continue;
 }
 0x110a2e9e => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x110a2e5d; continue; }
  pc = 0x110a2eaa; continue;
 }
 0x110a2eaa => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2eb0); }
 let mut pc: u32 = 0x110a2eb0;
 loop { match pc {
 0x110a2eb0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c68bu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a2ecd); f_110a2bd0(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = 0x111a8890u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a2edd); f_1102dec0(cpu);
  { let v: u32 = cpu.r32(0x111a8890u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a2f81; continue; }
  pc = 0x110a2eec; continue;
 }
 0x110a2eec => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a2ef3); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a2f0d; continue; }
  pc = 0x110a2f04; continue;
 }
 0x110a2f04 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a2f0b); f_110a0190(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a2f0d; continue;
 }
 0x110a2f0d => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a2f35); f_1102e2c0(cpu);
  { let v: u32 = 0x40u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a2f40); f_1102dec0(cpu);
  { let v: u32 = 0x44u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a2f4b); f_1102dec0(cpu);
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x11179c2cu32); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x111a8890u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a2eec; continue; }
  pc = 0x110a2f81; continue;
 }
 0x110a2f81 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2fa0); }
 let mut pc: u32 = 0x110a2fa0;
 loop { match pc {
 0x110a2fa0 => {
  { let v: u32 = cpu.r32(0x111a88a4u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110a2fe3; continue; }
  pc = 0x110a2fb0; continue;
 }
 0x110a2fb0 => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x110a2fb1; continue;
 }
 0x110a2fb1 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a2fbc; continue; }
  pc = 0x110a2fb7; continue;
 }
 0x110a2fb7 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a2fcc; continue; }
  pc = 0x110a2fbc; continue;
 }
 0x110a2fbc => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a2fc9); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a2fcc; continue;
 }
 0x110a2fcc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  cpu.push(0x110a2fd7); f_110a1100(cpu);
  { let v: u32 = cpu.r32(0x111a88a4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.eax))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a2fb1; continue; }
  pc = 0x110a2fe2; continue;
 }
 0x110a2fe2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x110a2fe3; continue;
 }
 0x110a2fe3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a2ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a2ff0); }
 let mut pc: u32 = 0x110a2ff0;
 loop { match pc {
 0x110a2ff0 => {
  { let v: u32 = cpu.r32(0x111a88a4u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110a3033; continue; }
  pc = 0x110a3000; continue;
 }
 0x110a3000 => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x110a3001; continue;
 }
 0x110a3001 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a300c; continue; }
  pc = 0x110a3007; continue;
 }
 0x110a3007 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a301c; continue; }
  pc = 0x110a300c; continue;
 }
 0x110a300c => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a3019); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a301c; continue;
 }
 0x110a301c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  cpu.push(0x110a3027); f_110a1750(cpu);
  { let v: u32 = cpu.r32(0x111a88a4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.eax))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a3001; continue; }
  pc = 0x110a3032; continue;
 }
 0x110a3032 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x110a3033; continue;
 }
 0x110a3033 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3040); }
 let mut pc: u32 = 0x110a3040;
 loop { match pc {
 0x110a3040 => {
  { let v: u8 = cpu.r8(0x111a8878u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x110a3051; continue; }
  pc = 0x110a304c; continue;
 }
 0x110a304c => {
  cpu.push(0x110a3051); f_110a3110(cpu);
  pc = 0x110a3051; continue;
 }
 0x110a3051 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11178670u32; cpu.push(v); }
  { let v = 0x1117a4d4u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x111a87f4u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x111a8624u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x111a8888u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x111a86ccu32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x111a8884u32, v); }
  let t = cpu.r32(0x111969f4u32); cpu.push(0x110a3080); cpu.call(t);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1117a4ccu32; cpu.push(v); }
  { let v = 0x1117a4bcu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111a8880u32, v); }
  let t = cpu.r32(0x111969f4u32); cpu.push(0x110a3096); cpu.call(t);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11178670u32; cpu.push(v); }
  { let v = 0x1117a4acu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111a887cu32, v); }
  let t = cpu.r32(0x111969f4u32); cpu.push(0x110a30ac); cpu.call(t);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11178670u32; cpu.push(v); }
  { let v = 0x1117a4a4u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111a888cu32, v); }
  let t = cpu.r32(0x111969f4u32); cpu.push(0x110a30c2); cpu.call(t);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11178670u32; cpu.push(v); }
  { let v = 0x1117a494u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111a87f0u32, v); }
  let t = cpu.r32(0x111969f4u32); cpu.push(0x110a30d8); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x3cu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x111a86c8u32, v); }
  cpu.push(0x110a30e5); f_110658e0(cpu);
  cpu.push(0x110a30ea); f_1109e900(cpu);
  cpu.push(0x110a30ef); f_110a2bd0(cpu);
  cpu.push(0x110a30f4); f_110a2fa0(cpu);
  cpu.push(0x110a30f9); f_1109eaf0(cpu);
  { let v: u8 = 0x1u8; cpu.w8(0x111a8878u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3110); }
 let mut pc: u32 = 0x110a3110;
 loop { match pc {
 0x110a3110 => {
  { let v: u8 = cpu.r8(0x111a8878u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x110a3261; continue; }
  pc = 0x110a3120; continue;
 }
 0x110a3120 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a3126); f_1109e990(cpu);
  cpu.push(0x110a312b); f_110a2ff0(cpu);
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110a31ca; continue; }
  pc = 0x110a3139; continue;
 }
 0x110a3139 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a319f; continue; }
  pc = 0x110a3141; continue;
 }
 0x110a3141 => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x110a3142; continue;
 }
 0x110a3142 => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a314b; continue; }
  pc = 0x110a3146; continue;
 }
 0x110a3146 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a315b; continue; }
  pc = 0x110a314b; continue;
 }
 0x110a314b => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a3158); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a315b; continue;
 }
 0x110a315b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110a3193; continue; }
  pc = 0x110a3165; continue;
 }
 0x110a3165 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a318a; continue; }
  pc = 0x110a316b; continue;
 }
 0x110a316b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a3188; continue; }
  pc = 0x110a3174; continue;
 }
 0x110a3174 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a3188; continue; }
  pc = 0x110a3178; continue;
 }
 0x110a3178 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a317f); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a3185); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a3188; continue;
 }
 0x110a3188 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a318a; continue;
 }
 0x110a318a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a3190); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a3193; continue;
 }
 0x110a3193 => {
  { let v: u32 = cpu.r32(0x111a8898u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a3142; continue; }
  pc = 0x110a319e; continue;
 }
 0x110a319e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x110a319f; continue;
 }
 0x110a319f => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  if cpu.zf { pc = 0x110a31c4; continue; }
  pc = 0x110a31a4; continue;
 }
 0x110a31a4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a31b3; continue; }
  pc = 0x110a31aa; continue;
 }
 0x110a31aa => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a31b0); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a31b3; continue;
 }
 0x110a31b3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a31c1); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a31c4; continue;
 }
 0x110a31c4 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x111a8898u32, v); }
  pc = 0x110a31ca; continue;
 }
 0x110a31ca => {
  { let v: u32 = cpu.r32(0x111a88a4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110a31fa; continue; }
  pc = 0x110a31d4; continue;
 }
 0x110a31d4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a31e3; continue; }
  pc = 0x110a31da; continue;
 }
 0x110a31da => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a31e0); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a31e3; continue;
 }
 0x110a31e3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a31f1); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x111a88a4u32, v); }
  pc = 0x110a31fa; continue;
 }
 0x110a31fa => {
  { let v: u32 = cpu.r32(0x111a889cu32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110a322a; continue; }
  pc = 0x110a3204; continue;
 }
 0x110a3204 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a3213; continue; }
  pc = 0x110a320a; continue;
 }
 0x110a320a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a3210); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a3213; continue;
 }
 0x110a3213 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a3221); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x111a889cu32, v); }
  pc = 0x110a322a; continue;
 }
 0x110a322a => {
  { let v: u32 = cpu.r32(0x111a88a0u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110a325a; continue; }
  pc = 0x110a3234; continue;
 }
 0x110a3234 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a3243; continue; }
  pc = 0x110a323a; continue;
 }
 0x110a323a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a3240); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a3243; continue;
 }
 0x110a3243 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a3251); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x111a88a0u32, v); }
  pc = 0x110a325a; continue;
 }
 0x110a325a => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x111a8878u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x110a3261; continue;
 }
 0x110a3261 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3270); }
 let mut pc: u32 = 0x110a3270;
 loop { match pc {
 0x110a3270 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x111555ccu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a32c9; continue; }
  pc = 0x110a3298; continue;
 }
 0x110a3298 => {
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x110a32ae; continue; }
  pc = 0x110a32a2; continue;
 }
 0x110a32a2 => {
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a32ae => {
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a32c9; continue;
 }
 0x110a32c9 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a32d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a32d0); }
 let mut pc: u32 = 0x110a32d0;
 loop { match pc {
 0x110a32d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x110a32e3; continue; }
  pc = 0x110a32dc; continue;
 }
 0x110a32dc => {
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x110a32e3); f_110a33c0(cpu);
  pc = 0x110a32e3; continue;
 }
 0x110a32e3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a32f7; continue; }
  pc = 0x110a32ed; continue;
 }
 0x110a32ed => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a32f7); f_110a33c0(cpu);
  pc = 0x110a32f7; continue;
 }
 0x110a32f7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a3349; continue; }
  pc = 0x110a332d; continue;
 }
 0x110a332d => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110a3349; continue; }
  pc = 0x110a3331; continue;
 }
 0x110a3331 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a3340; continue; }
  pc = 0x110a3337; continue;
 }
 0x110a3337 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a333d); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a3340; continue;
 }
 0x110a3340 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a3346); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a3349; continue;
 }
 0x110a3349 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a335b; continue;
 }
 0x110a335b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a335b; continue; }
  pc = 0x110a3366; continue;
 }
 0x110a3366 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a336e; continue;
 }
 0x110a336e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a336e; continue; }
  pc = 0x110a3379; continue;
 }
 0x110a3379 => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a3381; continue;
 }
 0x110a3381 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a3381; continue; }
  pc = 0x110a338c; continue;
 }
 0x110a338c => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a3394; continue;
 }
 0x110a3394 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a3394; continue; }
  pc = 0x110a339f; continue;
 }
 0x110a339f => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a33c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a33c0); }
 let mut pc: u32 = 0x110a33c0;
 loop { match pc {
 0x110a33c0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c6b6u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a3404; continue; }
  pc = 0x110a33e8; continue;
 }
 0x110a33e8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110a33f6; continue; }
  pc = 0x110a33ef; continue;
 }
 0x110a33ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a33f6); cpu.call(t);
  pc = 0x110a33f6; continue;
 }
 0x110a33f6 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110a359f; continue;
 }
 0x110a3404 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a3455; continue; }
  pc = 0x110a3412; continue;
 }
 0x110a3412 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a3426); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a344d; continue; }
  pc = 0x110a3435; continue;
 }
 0x110a3435 => {
  { let v = 0x110a1870u32; cpu.push(v); }
  { let v = 0x110a17b0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x44u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110a344d); f_11139ec9(cpu);
  pc = 0x110a344d; continue;
 }
 0x110a344d => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110a359f; continue;
 }
 0x110a3455 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a345f; continue; }
  pc = 0x110a345c; continue;
 }
 0x110a345c => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110a345f; continue;
 }
 0x110a345f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110a3476); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a34a1; continue; }
  pc = 0x110a3489; continue;
 }
 0x110a3489 => {
  { let v = 0x110a1870u32; cpu.push(v); }
  { let v = 0x110a17b0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x44u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x110a34a1); f_11139ec9(cpu);
  pc = 0x110a34a1; continue;
 }
 0x110a34a1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a3592; continue; }
  pc = 0x110a34bf; continue;
 }
 0x110a34bf => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32; cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a34d7; continue;
 }
 0x110a34d3 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x110a34d7; continue;
 }
 0x110a34d7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a351b; continue; }
  pc = 0x110a34ff; continue;
 }
 0x110a34ff => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110a351b; continue; }
  pc = 0x110a3503; continue;
 }
 0x110a3503 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a3512; continue; }
  pc = 0x110a3509; continue;
 }
 0x110a3509 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a350f); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a3512; continue;
 }
 0x110a3512 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a3518); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a351b; continue;
 }
 0x110a351b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a352d; continue;
 }
 0x110a352d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a352d; continue; }
  pc = 0x110a3538; continue;
 }
 0x110a3538 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a3540; continue;
 }
 0x110a3540 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a3540; continue; }
  pc = 0x110a354b; continue;
 }
 0x110a354b => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a3553; continue;
 }
 0x110a3553 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a3553; continue; }
  pc = 0x110a355e; continue;
 }
 0x110a355e => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a3566; continue;
 }
 0x110a3566 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a3566; continue; }
  pc = 0x110a3571; continue;
 }
 0x110a3571 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x44u32); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110a34d3; continue; }
  pc = 0x110a358e; continue;
 }
 0x110a358e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110a3592; continue;
 }
 0x110a3592 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110a359f; continue; }
  pc = 0x110a3596; continue;
 }
 0x110a3596 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110a359f); cpu.call(t);
  pc = 0x110a359f; continue;
 }
 0x110a359f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a35c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a35c0); }
 let mut pc: u32 = 0x110a35c0;
 loop { match pc {
 0x110a35c0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a35d1; continue; }
  pc = 0x110a35cc; continue;
 }
 0x110a35cc => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a35e1; continue; }
  pc = 0x110a35d1; continue;
 }
 0x110a35d1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a35de); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110a35e1; continue;
 }
 0x110a35e1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a35f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a35f0); }
 let mut pc: u32 = 0x110a35f0;
 loop { match pc {
 0x110a35f0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a364a; continue; }
  pc = 0x110a360c; continue;
 }
 0x110a360c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.zf { pc = 0x110a3634; continue; }
  pc = 0x110a3617; continue;
 }
 0x110a3617 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if !cpu.zf { pc = 0x110a362d; continue; }
  pc = 0x110a3624; continue;
 }
 0x110a3624 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a362d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a3634; continue;
 }
 0x110a3634 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x110a364a; continue;
 }
 0x110a364a => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3650); }
 let mut pc: u32 = 0x110a3650;
 loop { match pc {
 0x110a3650 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x110a3688; continue; }
  pc = 0x110a365d; continue;
 }
 0x110a365d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x110a1870u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x44u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a3672); f_11139deb(cpu);
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a3680; continue; }
  pc = 0x110a3677; continue;
 }
 0x110a3677 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a367d); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110a3680; continue;
 }
 0x110a3680 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a3688 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a368f); f_110a1870(cpu);
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a369d; continue; }
  pc = 0x110a3694; continue;
 }
 0x110a3694 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a369a); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110a369d; continue;
 }
 0x110a369d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a36b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a36b0); }
 let mut pc: u32 = 0x110a36b0;
 loop { match pc {
 0x110a36b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a36f7; continue; }
  pc = 0x110a36db; continue;
 }
 0x110a36db => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110a36f7; continue; }
  pc = 0x110a36df; continue;
 }
 0x110a36df => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a36ee; continue; }
  pc = 0x110a36e5; continue;
 }
 0x110a36e5 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a36eb); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a36ee; continue;
 }
 0x110a36ee => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a36f4); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a36f7; continue;
 }
 0x110a36f7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a3709; continue;
 }
 0x110a3709 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a3709; continue; }
  pc = 0x110a3714; continue;
 }
 0x110a3714 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a371c; continue;
 }
 0x110a371c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a371c; continue; }
  pc = 0x110a3727; continue;
 }
 0x110a3727 => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a372f; continue;
 }
 0x110a372f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a372f; continue; }
  pc = 0x110a373a; continue;
 }
 0x110a373a => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x110a3742; continue;
 }
 0x110a3742 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110a3742; continue; }
  pc = 0x110a374d; continue;
 }
 0x110a374d => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3760); }
 let mut pc: u32 = 0x110a3760;
 loop { match pc {
 0x110a3760 => {
  cpu.push(0x110a3765); f_110a3770(cpu);
  pc = 0x110a37a0; continue;
 }
 0x110a37a0 => {
  { let v = 0x110a37b0u32; cpu.push(v); }
  cpu.push(0x110a37aa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3770); }
 let mut pc: u32 = 0x110a3770;
 loop { match pc {
 0x110a3770 => {
  { let v = 0x194u32; cpu.push(v); }
  { let v = 0x110a37d0u32; cpu.push(v); }
  { let v = 0x111a9da8u32; cpu.push(v); }
  { let v = 0x1116f1f4u32; cpu.push(v); }
  { let v = 0x1117a7acu32; cpu.push(v); }
  { let v = 0x1117a7a0u32; cpu.push(v); }
  { let v: u32 = 0x111a8ac8u32; cpu.ecx = v; }
  cpu.push(0x110a3798); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a37b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a37b0); }
 let mut pc: u32 = 0x110a37b0;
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
 0x110a37b0 => {
  { let v: u8 = cpu.r8(0x111a8964u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a37ce; continue; }
  pc = 0x110a37bc; continue;
 }
 0x110a37bc => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8964u32, v); }
  { let v: u32 = 0x111a8ac8u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a37ce => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a37d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a37d0); }
 let mut pc: u32 = 0x110a37d0;
 loop { match pc {
 0x110a37d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c6cbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x194u32; cpu.push(v); }
  cpu.push(0x110a37f0); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a3819; continue; }
  pc = 0x110a3803; continue;
 }
 0x110a3803 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a380a); f_110a3840(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a3819 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3830); }
 let mut pc: u32 = 0x110a3830;
 loop { match pc {
 0x110a3830 => {
  { let v: u32 = 0x111a8ac8u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3840); }
 let mut pc: u32 = 0x110a3840;
 loop { match pc {
 0x110a3840 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c6f3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a3864); f_11074900(cpu);
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111555dcu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a3879); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x1u8; cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a3897; continue; }
  pc = 0x110a3889; continue;
 }
 0x110a3889 => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a3895); f_110a01f0(cpu);
  pc = 0x110a3899; continue;
 }
 0x110a3897 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a3899; continue;
 }
 0x110a3899 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xc1300000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a38ad); f_110a26b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a38c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a38c0); }
 let mut pc: u32 = 0x110a38c0;
 loop { match pc {
 0x110a38c0 => {
  cpu.push(0x110a38c5); f_110a38d0(cpu);
  pc = 0x110a3900; continue;
 }
 0x110a3900 => {
  { let v = 0x110a3910u32; cpu.push(v); }
  cpu.push(0x110a390a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a38d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a38d0); }
 let mut pc: u32 = 0x110a38d0;
 loop { match pc {
 0x110a38d0 => {
  { let v = 0x194u32; cpu.push(v); }
  { let v = 0x110a3930u32; cpu.push(v); }
  { let v = 0x111a9db0u32; cpu.push(v); }
  { let v = 0x1116f1f4u32; cpu.push(v); }
  { let v = 0x1117a7c4u32; cpu.push(v); }
  { let v = 0x1117a7b8u32; cpu.push(v); }
  { let v: u32 = 0x111a8968u32; cpu.ecx = v; }
  cpu.push(0x110a38f8); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3910); }
 let mut pc: u32 = 0x110a3910;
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
 0x110a3910 => {
  { let v: u8 = cpu.r8(0x111a8a16u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a392e; continue; }
  pc = 0x110a391c; continue;
 }
 0x110a391c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8a16u32, v); }
  { let v: u32 = 0x111a8968u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a392e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3930); }
 let mut pc: u32 = 0x110a3930;
 loop { match pc {
 0x110a3930 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c70bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x194u32; cpu.push(v); }
  cpu.push(0x110a3950); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a3979; continue; }
  pc = 0x110a3963; continue;
 }
 0x110a3963 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a396a); f_110a39a0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a3979 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3990); }
 let mut pc: u32 = 0x110a3990;
 loop { match pc {
 0x110a3990 => {
  { let v: u32 = 0x111a8968u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a39a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a39a0); }
 let mut pc: u32 = 0x110a39a0;
 loop { match pc {
 0x110a39a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c733u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a39c4); f_11074900(cpu);
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1115564cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a39d9); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x1u8; cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a39f7; continue; }
  pc = 0x110a39e9; continue;
 }
 0x110a39e9 => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a39f5); f_110a01f0(cpu);
  pc = 0x110a39f9; continue;
 }
 0x110a39f7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a39f9; continue;
 }
 0x110a39f9 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xc1300000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a3a0d); f_110a26b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3a20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3a20); }
 let mut pc: u32 = 0x110a3a20;
 loop { match pc {
 0x110a3a20 => {
  f_11074d50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3a30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3a30); }
 let mut pc: u32 = 0x110a3a30;
 loop { match pc {
 0x110a3a30 => {
  cpu.push(0x110a3a35); f_110a3a40(cpu);
  pc = 0x110a3a70; continue;
 }
 0x110a3a70 => {
  { let v = 0x110a3a80u32; cpu.push(v); }
  cpu.push(0x110a3a7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3a40); }
 let mut pc: u32 = 0x110a3a40;
 loop { match pc {
 0x110a3a40 => {
  { let v = 0x194u32; cpu.push(v); }
  { let v = 0x110a3aa0u32; cpu.push(v); }
  { let v = 0x111a9db8u32; cpu.push(v); }
  { let v = 0x1116f1f4u32; cpu.push(v); }
  { let v = 0x1117a7dcu32; cpu.push(v); }
  { let v = 0x1117a7d0u32; cpu.push(v); }
  { let v: u32 = 0x111a9328u32; cpu.ecx = v; }
  cpu.push(0x110a3a68); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3a80); }
 let mut pc: u32 = 0x110a3a80;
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
 0x110a3a80 => {
  { let v: u8 = cpu.r8(0x111a8a15u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a3a9e; continue; }
  pc = 0x110a3a8c; continue;
 }
 0x110a3a8c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8a15u32, v); }
  { let v: u32 = 0x111a9328u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a3a9e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3aa0); }
 let mut pc: u32 = 0x110a3aa0;
 loop { match pc {
 0x110a3aa0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c74bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x194u32; cpu.push(v); }
  cpu.push(0x110a3ac0); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a3ae9; continue; }
  pc = 0x110a3ad3; continue;
 }
 0x110a3ad3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a3ada); f_110a3b10(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a3ae9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3b00); }
 let mut pc: u32 = 0x110a3b00;
 loop { match pc {
 0x110a3b00 => {
  { let v: u32 = 0x111a9328u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3b10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3b10); }
 let mut pc: u32 = 0x110a3b10;
 loop { match pc {
 0x110a3b10 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c773u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a3b34); f_11074900(cpu);
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111556bcu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a3b49); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x1u8; cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a3b67; continue; }
  pc = 0x110a3b59; continue;
 }
 0x110a3b59 => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a3b65); f_110a01f0(cpu);
  pc = 0x110a3b69; continue;
 }
 0x110a3b67 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a3b69; continue;
 }
 0x110a3b69 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xc1300000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a3b7d); f_110a26b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3b90); }
 let mut pc: u32 = 0x110a3b90;
 loop { match pc {
 0x110a3b90 => {
  cpu.push(0x110a3b95); f_110a3ba0(cpu);
  pc = 0x110a3bd0; continue;
 }
 0x110a3bd0 => {
  { let v = 0x110a3be0u32; cpu.push(v); }
  cpu.push(0x110a3bda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3ba0); }
 let mut pc: u32 = 0x110a3ba0;
 loop { match pc {
 0x110a3ba0 => {
  { let v = 0x194u32; cpu.push(v); }
  { let v = 0x110a3c00u32; cpu.push(v); }
  { let v = 0x111a9dc0u32; cpu.push(v); }
  { let v = 0x1116f1f4u32; cpu.push(v); }
  { let v = 0x1117a7f4u32; cpu.push(v); }
  { let v = 0x1117a7e8u32; cpu.push(v); }
  { let v: u32 = 0x111a89e8u32; cpu.ecx = v; }
  cpu.push(0x110a3bc8); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3be0); }
 let mut pc: u32 = 0x110a3be0;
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
 0x110a3be0 => {
  { let v: u8 = cpu.r8(0x111a8a14u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a3bfe; continue; }
  pc = 0x110a3bec; continue;
 }
 0x110a3bec => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8a14u32, v); }
  { let v: u32 = 0x111a89e8u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a3bfe => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3c00); }
 let mut pc: u32 = 0x110a3c00;
 loop { match pc {
 0x110a3c00 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c78bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x194u32; cpu.push(v); }
  cpu.push(0x110a3c21); f_11065bd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a3c43; continue; }
  pc = 0x110a3c34; continue;
 }
 0x110a3c34 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a3c3b); f_11074900(cpu);
  { let v: u32 = 0x1115572cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x110a3c43; continue;
 }
 0x110a3c43 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3c60); }
 let mut pc: u32 = 0x110a3c60;
 loop { match pc {
 0x110a3c60 => {
  { let v: u32 = 0x111a89e8u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3c70); }
 let mut pc: u32 = 0x110a3c70;
 loop { match pc {
 0x110a3c70 => {
  cpu.push(0x110a3c75); f_110a3c80(cpu);
  pc = 0x110a3ca0; continue;
 }
 0x110a3ca0 => {
  { let v = 0x110a3cb0u32; cpu.push(v); }
  cpu.push(0x110a3caa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3c80); }
 let mut pc: u32 = 0x110a3c80;
 loop { match pc {
 0x110a3c80 => {
  { let v = 0x1117a814u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117a804u32; cpu.push(v); }
  { let v: u32 = 0x111a8b98u32; cpu.ecx = v; }
  cpu.push(0x110a3c9a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3cb0); }
 let mut pc: u32 = 0x110a3cb0;
 loop { match pc {
 0x110a3cb0 => {
  { let v: u32 = 0x111a8b98u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3cc0); }
 let mut pc: u32 = 0x110a3cc0;
 loop { match pc {
 0x110a3cc0 => {
  cpu.push(0x110a3cc5); f_110a3cd0(cpu);
  pc = 0x110a3cf0; continue;
 }
 0x110a3cf0 => {
  { let v = 0x110a3d00u32; cpu.push(v); }
  cpu.push(0x110a3cfa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3cd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3cd0); }
 let mut pc: u32 = 0x110a3cd0;
 loop { match pc {
 0x110a3cd0 => {
  { let v = 0x1117a83cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117a82cu32; cpu.push(v); }
  { let v: u32 = 0x111a9cd8u32; cpu.ecx = v; }
  cpu.push(0x110a3cea); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3d00); }
 let mut pc: u32 = 0x110a3d00;
 loop { match pc {
 0x110a3d00 => {
  { let v: u32 = 0x111a9cd8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3d10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3d10); }
 let mut pc: u32 = 0x110a3d10;
 loop { match pc {
 0x110a3d10 => {
  cpu.push(0x110a3d15); f_110a3d20(cpu);
  pc = 0x110a3d50; continue;
 }
 0x110a3d50 => {
  { let v = 0x110a3d60u32; cpu.push(v); }
  cpu.push(0x110a3d5a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3d20); }
 let mut pc: u32 = 0x110a3d20;
 loop { match pc {
 0x110a3d20 => {
  { let v = 0x1117a870u32; cpu.push(v); }
  { let v = 0x11170cecu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117a864u32; cpu.push(v); }
  { let v: u32 = 0x111a91c8u32; cpu.ecx = v; }
  cpu.push(0x110a3d40); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3d60); }
 let mut pc: u32 = 0x110a3d60;
 loop { match pc {
 0x110a3d60 => {
  { let v: u32 = 0x111a91c8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3d70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3d70); }
 let mut pc: u32 = 0x110a3d70;
 loop { match pc {
 0x110a3d70 => {
  cpu.push(0x110a3d75); f_110a3d80(cpu);
  pc = 0x110a3db0; continue;
 }
 0x110a3db0 => {
  { let v = 0x110a3dc0u32; cpu.push(v); }
  cpu.push(0x110a3dba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3d80); }
 let mut pc: u32 = 0x110a3d80;
 loop { match pc {
 0x110a3d80 => {
  { let v = 0x1117a894u32; cpu.push(v); }
  { let v = 0x1116fcb0u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117a888u32; cpu.push(v); }
  { let v: u32 = 0x111a9588u32; cpu.ecx = v; }
  cpu.push(0x110a3da0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3dc0); }
 let mut pc: u32 = 0x110a3dc0;
 loop { match pc {
 0x110a3dc0 => {
  { let v: u32 = 0x111a9588u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3dd0); }
 let mut pc: u32 = 0x110a3dd0;
 loop { match pc {
 0x110a3dd0 => {
  cpu.push(0x110a3dd5); f_110a3de0(cpu);
  pc = 0x110a3e10; continue;
 }
 0x110a3e10 => {
  { let v = 0x110a3e20u32; cpu.push(v); }
  cpu.push(0x110a3e1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3de0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3de0); }
 let mut pc: u32 = 0x110a3de0;
 loop { match pc {
 0x110a3de0 => {
  { let v = 0x1117a8b8u32; cpu.push(v); }
  { let v = 0x11175594u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117a8acu32; cpu.push(v); }
  { let v: u32 = 0x111a9b18u32; cpu.ecx = v; }
  cpu.push(0x110a3e00); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3e20); }
 let mut pc: u32 = 0x110a3e20;
 loop { match pc {
 0x110a3e20 => {
  { let v: u32 = 0x111a9b18u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3e30); }
 let mut pc: u32 = 0x110a3e30;
 loop { match pc {
 0x110a3e30 => {
  cpu.push(0x110a3e35); f_110a3e40(cpu);
  pc = 0x110a3e70; continue;
 }
 0x110a3e70 => {
  { let v = 0x110a3e80u32; cpu.push(v); }
  cpu.push(0x110a3e7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3e40); }
 let mut pc: u32 = 0x110a3e40;
 loop { match pc {
 0x110a3e40 => {
  { let v = 0x1117a8ecu32; cpu.push(v); }
  { let v = 0x1117a8e0u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117a8d0u32; cpu.push(v); }
  { let v: u32 = 0x111a8af8u32; cpu.ecx = v; }
  cpu.push(0x110a3e60); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3e80); }
 let mut pc: u32 = 0x110a3e80;
 loop { match pc {
 0x110a3e80 => {
  { let v: u32 = 0x111a8af8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3e90); }
 let mut pc: u32 = 0x110a3e90;
 loop { match pc {
 0x110a3e90 => {
  cpu.push(0x110a3e95); f_110a3ea0(cpu);
  pc = 0x110a3ed0; continue;
 }
 0x110a3ed0 => {
  { let v = 0x110a3ee0u32; cpu.push(v); }
  cpu.push(0x110a3eda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3ea0); }
 let mut pc: u32 = 0x110a3ea0;
 loop { match pc {
 0x110a3ea0 => {
  { let v = 0x1117a914u32; cpu.push(v); }
  { let v = 0x1117a8e0u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117a904u32; cpu.push(v); }
  { let v: u32 = 0x111a8a18u32; cpu.ecx = v; }
  cpu.push(0x110a3ec0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3ee0); }
 let mut pc: u32 = 0x110a3ee0;
 loop { match pc {
 0x110a3ee0 => {
  { let v: u32 = 0x111a8a18u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3ef0); }
 let mut pc: u32 = 0x110a3ef0;
 loop { match pc {
 0x110a3ef0 => {
  cpu.push(0x110a3ef5); f_110a3f00(cpu);
  pc = 0x110a3f30; continue;
 }
 0x110a3f30 => {
  { let v = 0x110a3f40u32; cpu.push(v); }
  cpu.push(0x110a3f3a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3f00); }
 let mut pc: u32 = 0x110a3f00;
 loop { match pc {
 0x110a3f00 => {
  { let v = 0x1117a950u32; cpu.push(v); }
  { let v = 0x11173638u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11173638u32; cpu.push(v); }
  { let v: u32 = 0x111a97c8u32; cpu.ecx = v; }
  cpu.push(0x110a3f20); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3f40); }
 let mut pc: u32 = 0x110a3f40;
 loop { match pc {
 0x110a3f40 => {
  { let v: u32 = 0x111a97c8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3f50); }
 let mut pc: u32 = 0x110a3f50;
 loop { match pc {
 0x110a3f50 => {
  cpu.push(0x110a3f55); f_110a3f60(cpu);
  pc = 0x110a3f90; continue;
 }
 0x110a3f90 => {
  { let v = 0x110a3fa0u32; cpu.push(v); }
  cpu.push(0x110a3f9a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3f60); }
 let mut pc: u32 = 0x110a3f60;
 loop { match pc {
 0x110a3f60 => {
  { let v = 0x1117a984u32; cpu.push(v); }
  { let v = 0x1117a978u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117a978u32; cpu.push(v); }
  { let v: u32 = 0x111a9628u32; cpu.ecx = v; }
  cpu.push(0x110a3f80); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3fa0); }
 let mut pc: u32 = 0x110a3fa0;
 loop { match pc {
 0x110a3fa0 => {
  { let v: u32 = 0x111a9628u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3fb0); }
 let mut pc: u32 = 0x110a3fb0;
 loop { match pc {
 0x110a3fb0 => {
  cpu.push(0x110a3fb5); f_110a3fc0(cpu);
  pc = 0x110a3fe0; continue;
 }
 0x110a3fe0 => {
  { let v = 0x110a3ff0u32; cpu.push(v); }
  cpu.push(0x110a3fea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3fc0); }
 let mut pc: u32 = 0x110a3fc0;
 loop { match pc {
 0x110a3fc0 => {
  { let v = 0x1117a9a4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x11173a90u32; cpu.push(v); }
  { let v: u32 = 0x111a9818u32; cpu.ecx = v; }
  cpu.push(0x110a3fda); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a3ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a3ff0); }
 let mut pc: u32 = 0x110a3ff0;
 loop { match pc {
 0x110a3ff0 => {
  { let v: u32 = 0x111a9818u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4000); }
 let mut pc: u32 = 0x110a4000;
 loop { match pc {
 0x110a4000 => {
  cpu.push(0x110a4005); f_110a4010(cpu);
  pc = 0x110a4040; continue;
 }
 0x110a4040 => {
  { let v = 0x110a4050u32; cpu.push(v); }
  cpu.push(0x110a404a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4010); }
 let mut pc: u32 = 0x110a4010;
 loop { match pc {
 0x110a4010 => {
  { let v = 0x284u32; cpu.push(v); }
  { let v = 0x110a4070u32; cpu.push(v); }
  { let v = 0x1117a4e8u32; cpu.push(v); }
  { let v = 0x11173e7cu32; cpu.push(v); }
  { let v = 0x1117a9d4u32; cpu.push(v); }
  { let v = 0x1117a9c4u32; cpu.push(v); }
  { let v: u32 = 0x111a9b68u32; cpu.ecx = v; }
  cpu.push(0x110a4038); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4050); }
 let mut pc: u32 = 0x110a4050;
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
 0x110a4050 => {
  { let v: u8 = cpu.r8(0x111a8a17u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a406e; continue; }
  pc = 0x110a405c; continue;
 }
 0x110a405c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8a17u32, v); }
  { let v: u32 = 0x111a9b68u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a406e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4070); }
 let mut pc: u32 = 0x110a4070;
 loop { match pc {
 0x110a4070 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c7abu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x284u32; cpu.push(v); }
  cpu.push(0x110a4090); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a40b9; continue; }
  pc = 0x110a40a3; continue;
 }
 0x110a40a3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a40aa); f_110a5540(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a40b9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a40d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a40d0); }
 let mut pc: u32 = 0x110a40d0;
 loop { match pc {
 0x110a40d0 => {
  { let v: u32 = 0x111a9b68u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a40e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a40e0); }
 let mut pc: u32 = 0x110a40e0;
 loop { match pc {
 0x110a40e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110a4123; continue; }
  pc = 0x110a40f5; continue;
 }
 0x110a40f5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a4123; continue; }
  pc = 0x110a40fc; continue;
 }
 0x110a40fc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a410f; continue; }
  pc = 0x110a4100; continue;
 }
 0x110a4100 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a410c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110a410f; continue;
 }
 0x110a410f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a4117); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x248u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a4123 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a412f); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x248u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4150); }
 let mut pc: u32 = 0x110a4150;
 loop { match pc {
 0x110a4150 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a41a1; continue; }
  pc = 0x110a4168; continue;
 }
 0x110a4168 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a41a1; continue; }
  pc = 0x110a416f; continue;
 }
 0x110a416f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a4182; continue; }
  pc = 0x110a4173; continue;
 }
 0x110a4173 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a417f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a4182; continue;
 }
 0x110a4182 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a418f); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110a41c9; continue;
 }
 0x110a41a1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a41ad); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a41c9; continue;
 }
 0x110a41c9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x238u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x23cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x240u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a41f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a41f0); }
 let mut pc: u32 = 0x110a41f0;
 loop { match pc {
 0x110a41f0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a4241; continue; }
  pc = 0x110a4208; continue;
 }
 0x110a4208 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a4241; continue; }
  pc = 0x110a420f; continue;
 }
 0x110a420f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a4222; continue; }
  pc = 0x110a4213; continue;
 }
 0x110a4213 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a421f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a4222; continue;
 }
 0x110a4222 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a422f); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110a4269; continue;
 }
 0x110a4241 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a424d); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a4269; continue;
 }
 0x110a4269 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x250u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x254u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x258u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4290); }
 let mut pc: u32 = 0x110a4290;
 loop { match pc {
 0x110a4290 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a42e1; continue; }
  pc = 0x110a42a8; continue;
 }
 0x110a42a8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a42e1; continue; }
  pc = 0x110a42af; continue;
 }
 0x110a42af => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a42c2; continue; }
  pc = 0x110a42b3; continue;
 }
 0x110a42b3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a42bf); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a42c2; continue;
 }
 0x110a42c2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a42cf); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110a4309; continue;
 }
 0x110a42e1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a42ed); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a4309; continue;
 }
 0x110a4309 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x25cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x260u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x264u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4330); }
 let mut pc: u32 = 0x110a4330;
 loop { match pc {
 0x110a4330 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110a4373; continue; }
  pc = 0x110a4345; continue;
 }
 0x110a4345 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a4373; continue; }
  pc = 0x110a434c; continue;
 }
 0x110a434c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a435f; continue; }
  pc = 0x110a4350; continue;
 }
 0x110a4350 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a435c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110a435f; continue;
 }
 0x110a435f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a4367); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x22cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a4373 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a437f); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x22cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4390); }
 let mut pc: u32 = 0x110a4390;
 loop { match pc {
 0x110a4390 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x4cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a4400; continue; }
  pc = 0x110a43e8; continue;
 }
 0x110a43e8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x110a43ed); cpu.call(t);
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a43f6); f_110768b0(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a4400; continue;
 }
 0x110a4400 => {
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a4910; continue; }
  pc = 0x110a4410; continue;
 }
 0x110a4410 => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a4434; continue; }
  pc = 0x110a441b; continue;
 }
 0x110a441b => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a4434; continue; }
  pc = 0x110a4421; continue;
 }
 0x110a4421 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a4429); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a4430); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x110a4446; continue;
 }
 0x110a4434 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a4441); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110a4446; continue;
 }
 0x110a4446 => {
  { let v: u32 = cpu.r32(0x230u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x154u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a452d; continue; }
  pc = 0x110a4462; continue;
 }
 0x110a4462 => {
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a4471); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x44u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110a449e); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x48u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110a44cb); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x22cu32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x110a451b); f_1107ed70(cpu);
  { let v: u32 = cpu.r32(0x230u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a4462; continue; }
  pc = 0x110a452d; continue;
 }
 0x110a452d => {
  { let v: u32 = 0x1u32; cpu.w32(0x24cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x280u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a9cd8u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a4550); f_11012640(cpu);
  { let v: u32 = cpu.r32(0x25cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a455f); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x260u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532fcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153204u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x250u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  cpu.push(0x110a4594); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x264u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532fcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153204u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x254u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  cpu.push(0x110a45c9); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0xau32; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x258u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  cpu.push(0x110a45fc); f_110768b0(cpu);
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x110a4686; continue; }
  pc = 0x110a4606; continue;
 }
 0x110a4606 => {
  { let v: u32 = cpu.r32(0x248u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a4615); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x248u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a463e); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x78u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x248u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a4667); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x7cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x110a488c; continue;
 }
 0x110a4686 => {
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x238u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153300u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a4709; continue; }
  pc = 0x110a46fd; continue;
 }
 0x110a46fd => {
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a470b; continue;
 }
 0x110a4709 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x110a470b; continue;
 }
 0x110a470b => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153ab4u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a472a; continue; }
  pc = 0x110a471c; continue;
 }
 0x110a471c => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a472a; continue;
 }
 0x110a472a => {
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153300u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a4749; continue; }
  pc = 0x110a473b; continue;
 }
 0x110a473b => {
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a4749; continue;
 }
 0x110a4749 => {
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153ab4u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a4768; continue; }
  pc = 0x110a475a; continue;
 }
 0x110a475a => {
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a4768; continue;
 }
 0x110a4768 => {
  { let v = cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153300u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a4787; continue; }
  pc = 0x110a4779; continue;
 }
 0x110a4779 => {
  { let v = cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a4787; continue;
 }
 0x110a4787 => {
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153ab4u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a47a6; continue; }
  pc = 0x110a4798; continue;
 }
 0x110a4798 => {
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a47a6; continue;
 }
 0x110a47a6 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110a47b0); f_110dd3e0(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a47be); f_110dd3e0(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a47cc); f_110dd3e0(cpu);
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a47e6; continue; }
  pc = 0x110a47de; continue;
 }
 0x110a47de => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a47e6; continue;
 }
 0x110a47e6 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a47f7; continue; }
  pc = 0x110a47f1; continue;
 }
 0x110a47f1 => {
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a47f9; continue;
 }
 0x110a47f7 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x110a47f9; continue;
 }
 0x110a47f9 => {
  { let v = cpu.rf32(0x248u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110a4816; continue; }
  pc = 0x110a480c; continue;
 }
 0x110a480c => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x248u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a4816; continue;
 }
 0x110a4816 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153874u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x248u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  cpu.push(0x110a482b); f_11139dc4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153498u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf64(0x11153210u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x111a8b98u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x60u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x64u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x110a4882); f_11012640(cpu);
  { let v: u32 = 0x2u32; cpu.w32(0x24cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a488c; continue;
 }
 0x110a488c => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a4898); f_111194c0(cpu);
  { let v = cpu.rf32(0x244u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a490a; continue; }
  pc = 0x110a48ab; continue;
 }
 0x110a48ab => {
  { let v = cpu.rf32(0x244u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x244u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(0x110a490a); cpu.call(t);
  pc = 0x110a490a; continue;
 }
 0x110a490a => {
  { let v: u32 = cpu.ebx; cpu.w32(0x234u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a4910; continue;
 }
 0x110a4910 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4920); }
 let mut pc: u32 = 0x110a4920;
 loop { match pc {
 0x110a4920 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c7e6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a4b83; continue; }
  pc = 0x110a494f; continue;
 }
 0x110a494f => {
  { cpu.sub32(cpu.r32(0x280u32.wrapping_add(cpu.ecx)), cpu.ebx); }
  if cpu.zf { pc = 0x110a4975; continue; }
  pc = 0x110a4957; continue;
 }
 0x110a4957 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a4961); f_110a4ba0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x34u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a4975 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a49ab; continue; }
  pc = 0x110a4980; continue;
 }
 0x110a4980 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a49ab; continue; }
  pc = 0x110a4988; continue;
 }
 0x110a4988 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110a499d; continue; }
  pc = 0x110a498d; continue;
 }
 0x110a498d => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a499a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a499d; continue;
 }
 0x110a499d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a49a5); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a49bf; continue;
 }
 0x110a49ab => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a49b8); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a49bf; continue;
 }
 0x110a49bf => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a49f3; continue; }
  pc = 0x110a49c6; continue;
 }
 0x110a49c6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a49f3; continue; }
  pc = 0x110a49d2; continue;
 }
 0x110a49d2 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a49e6; continue; }
  pc = 0x110a49d6; continue;
 }
 0x110a49d6 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a49e3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a49e6; continue;
 }
 0x110a49e6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x110a49f1); f_1109df30(cpu);
  pc = 0x110a4a03; continue;
 }
 0x110a49f3 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a4a00); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a4a03; continue;
 }
 0x110a4a03 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a4a36; continue; }
  pc = 0x110a4a0a; continue;
 }
 0x110a4a0a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a4a36; continue; }
  pc = 0x110a4a12; continue;
 }
 0x110a4a12 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x110a4a27; continue; }
  pc = 0x110a4a17; continue;
 }
 0x110a4a17 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a4a24); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a4a27; continue;
 }
 0x110a4a27 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x110a4a32); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a4a48; continue;
 }
 0x110a4a36 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a4a43); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110a4a48; continue;
 }
 0x110a4a48 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = (cpu.r32(0x44u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.eax)), 0x40u8); }
  if cpu.zf { pc = 0x110a4a75; continue; }
  pc = 0x110a4a56; continue;
 }
 0x110a4a56 => {
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.eax)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x154u32.wrapping_add(cpu.eax), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x110a4b83; continue; }
  pc = 0x110a4a73; continue;
 }
 0x110a4a73 => {
  pc = 0x110a4a86; continue;
 }
 0x110a4a75 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x154u32.wrapping_add(cpu.eax)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110a4b83; continue; }
  pc = 0x110a4a86; continue;
 }
 0x110a4a86 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a4a8d); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a4aac; continue; }
  pc = 0x110a4a9c; continue;
 }
 0x110a4a9c => {
  { let v = 0x11193a20u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a4aa8); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110a4aae; continue;
 }
 0x110a4aac => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a4aae; continue;
 }
 0x110a4aae => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a4ae8; continue; }
  pc = 0x110a4abc; continue;
 }
 0x110a4abc => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110a4ac3); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x110a4ad6; continue; }
  pc = 0x110a4acc; continue;
 }
 0x110a4acc => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a4ad8; continue;
 }
 0x110a4ad6 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a4ad8; continue;
 }
 0x110a4ad8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a4ae8); f_11028600(cpu);
  pc = 0x110a4ae8; continue;
 }
 0x110a4ae8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a4af2); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x110a4b0b; continue; }
  pc = 0x110a4b02; continue;
 }
 0x110a4b02 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a4b0b); f_11028600(cpu);
  pc = 0x110a4b0b; continue;
 }
 0x110a4b0b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a4b20; continue; }
  pc = 0x110a4b15; continue;
 }
 0x110a4b15 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a4b20); f_11028600(cpu);
  pc = 0x110a4b20; continue;
 }
 0x110a4b20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110a4b35); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a4b6c; continue; }
  pc = 0x110a4b48; continue;
 }
 0x110a4b48 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a4b64; continue; }
  pc = 0x110a4b59; continue;
 }
 0x110a4b59 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a4b64; continue; }
  pc = 0x110a4b5d; continue;
 }
 0x110a4b5d => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a4b64); f_11007780(cpu);
  pc = 0x110a4b64; continue;
 }
 0x110a4b64 => {
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110a4b6c; continue;
 }
 0x110a4b6c => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a4b79); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a4b83); f_110a21f0(cpu);
  pc = 0x110a4b83; continue;
 }
 0x110a4b83 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x34u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4ba0); }
 let mut pc: u32 = 0x110a4ba0;
 loop { match pc {
 0x110a4ba0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a4dc2; continue; }
  pc = 0x110a4bcd; continue;
 }
 0x110a4bcd => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a4bf3; continue; }
  pc = 0x110a4bd8; continue;
 }
 0x110a4bd8 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a4bf3; continue; }
  pc = 0x110a4bde; continue;
 }
 0x110a4bde => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a4be6); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a4bed); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a4c0b; continue;
 }
 0x110a4bf3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a4c00); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a4c0b; continue;
 }
 0x110a4c0b => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a4c29; continue; }
  pc = 0x110a4c12; continue;
 }
 0x110a4c12 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a4c29; continue; }
  pc = 0x110a4c18; continue;
 }
 0x110a4c18 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x110a4c20); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a4c27); f_1109df30(cpu);
  pc = 0x110a4c39; continue;
 }
 0x110a4c29 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a4c36); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a4c39; continue;
 }
 0x110a4c39 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a4c59; continue; }
  pc = 0x110a4c40; continue;
 }
 0x110a4c40 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a4c59; continue; }
  pc = 0x110a4c46; continue;
 }
 0x110a4c46 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x110a4c4e); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a4c55); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110a4c6b; continue;
 }
 0x110a4c59 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a4c66); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a4c6b; continue;
 }
 0x110a4c6b => {
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if cpu.zf { pc = 0x110a4c9d; continue; }
  pc = 0x110a4c76; continue;
 }
 0x110a4c76 => {
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x154u32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x110a4dc2; continue; }
  pc = 0x110a4c9b; continue;
 }
 0x110a4c9b => {
  pc = 0x110a4cb2; continue;
 }
 0x110a4c9d => {
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x154u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110a4dc2; continue; }
  pc = 0x110a4cb2; continue;
 }
 0x110a4cb2 => {
  { let v: u32 = cpu.r32(0x230u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a4d77; continue; }
  pc = 0x110a4cc0; continue;
 }
 0x110a4cc0 => {
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a4ccf); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x44u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110a4cfc); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x48u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110a4d29); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x110a4d74); f_1107ed70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x110a4d77; continue;
 }
 0x110a4d77 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) | 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.eax)), 0x1u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a4da6; continue; }
  pc = 0x110a4d9f; continue;
 }
 0x110a4d9f => {
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | 0x1u32; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a4da6; continue;
 }
 0x110a4da6 => {
  { let v = 0x44bb8000u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a4db2); f_1107beb0(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a4dc2); f_11012640(cpu);
  pc = 0x110a4dc2; continue;
 }
 0x110a4dc2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4dd0); }
 let mut pc: u32 = 0x110a4dd0;
 loop { match pc {
 0x110a4dd0 => {
  { let v: u32 = cpu.r32(0x158u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x16cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x154u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4df0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4df0); }
 let mut pc: u32 = 0x110a4df0;
 loop { match pc {
 0x110a4df0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x238u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x74u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x110a4e3f); cpu.call(t);
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.esi)), 0x80u8); }
  if cpu.zf { pc = 0x110a4e4c; continue; }
  pc = 0x110a4e45; continue;
 }
 0x110a4e45 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a4e4c); f_110a4dd0(cpu);
  pc = 0x110a4e4c; continue;
 }
 0x110a4e4c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a4e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a4e60); }
 let mut pc: u32 = 0x110a4e60;
 loop { match pc {
 0x110a4e60 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110a5184; continue; }
  pc = 0x110a4eae; continue;
 }
 0x110a4eae => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110a5184; continue; }
  pc = 0x110a4ec1; continue;
 }
 0x110a4ec1 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110a5184; continue; }
  pc = 0x110a4ed4; continue;
 }
 0x110a4ed4 => {
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a5184; continue; }
  pc = 0x110a4ee2; continue;
 }
 0x110a4ee2 => {
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x238u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110a4f47); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a512b; continue; }
  pc = 0x110a4f96; continue;
 }
 0x110a4f96 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153300u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a4fb5; continue; }
  pc = 0x110a4fa7; continue;
 }
 0x110a4fa7 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a4fb5; continue;
 }
 0x110a4fb5 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153ab4u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a4fd4; continue; }
  pc = 0x110a4fc6; continue;
 }
 0x110a4fc6 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a4fd4; continue;
 }
 0x110a4fd4 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153300u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a4ff3; continue; }
  pc = 0x110a4fe5; continue;
 }
 0x110a4fe5 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a4ff3; continue;
 }
 0x110a4ff3 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153ab4u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a5012; continue; }
  pc = 0x110a5004; continue;
 }
 0x110a5004 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a5012; continue;
 }
 0x110a5012 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153300u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a5031; continue; }
  pc = 0x110a5023; continue;
 }
 0x110a5023 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a5031; continue;
 }
 0x110a5031 => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153ab4u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a5050; continue; }
  pc = 0x110a5042; continue;
 }
 0x110a5042 => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a5050; continue;
 }
 0x110a5050 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110a505a); f_110dd3e0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a5068); f_110dd3e0(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a5076); f_110dd3e0(cpu);
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a5090; continue; }
  pc = 0x110a5088; continue;
 }
 0x110a5088 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a5090; continue;
 }
 0x110a5090 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a50a1; continue; }
  pc = 0x110a509b; continue;
 }
 0x110a509b => {
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a50a3; continue;
 }
 0x110a50a1 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x110a50a3; continue;
 }
 0x110a50a3 => {
  { let v = cpu.rf32(0x248u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153370u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153874u32); cpu.set_st(0, v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a50ce; continue; }
  pc = 0x110a50c0; continue;
 }
 0x110a50c0 => {
  { let v = cpu.rf32(0x248u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11154a88u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110a50ce; continue;
 }
 0x110a50ce => {
  cpu.push(0x110a50d3); f_11139dc4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = (cpu.r32(0x2cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153498u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf64(0x11153210u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x111a8b98u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x110a512b); f_11012640(cpu);
  pc = 0x110a512b; continue;
 }
 0x110a512b => {
  { let v: u32 = 0x274u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x2u32; cpu.w32(0x24cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x268u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x110a5172); cpu.call(t);
  { let v: u32 = 0x1u32; cpu.w32(0x280u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a5184 => {
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a5199); f_110a26b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a51b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a51b0); }
 let mut pc: u32 = 0x110a51b0;
 loop { match pc {
 0x110a51b0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c7fbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let a = cpu.st(0); let b = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110a5233; continue; }
  pc = 0x110a5211; continue;
 }
 0x110a5211 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110a5233; continue; }
  pc = 0x110a5220; continue;
 }
 0x110a5220 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x110a5499; continue; }
  pc = 0x110a5233; continue;
 }
 0x110a5233 => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x234u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110a5499; continue; }
  pc = 0x110a524a; continue;
 }
 0x110a524a => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a5270; continue; }
  pc = 0x110a5257; continue;
 }
 0x110a5257 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a5270; continue; }
  pc = 0x110a525d; continue;
 }
 0x110a525d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a5265); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a526c); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110a5282; continue;
 }
 0x110a5270 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a527d); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a5282; continue;
 }
 0x110a5282 => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.esi)), 0x2u8); }
  if cpu.zf { pc = 0x110a53ee; continue; }
  pc = 0x110a528c; continue;
 }
 0x110a528c => {
  { cpu.sub32(cpu.edi, cpu.r32(0x112cd7bcu32)); }
  if !cpu.zf { pc = 0x110a53ee; continue; }
  pc = 0x110a5298; continue;
 }
 0x110a5298 => {
  { let v: u32 = cpu.r32(0x230u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x110a5380; continue; }
  pc = 0x110a52c4; continue;
 }
 0x110a52c4 => {
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a52d3); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x3cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x44u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110a5300); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = (cpu.r32(0x3cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x48u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110a532d); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = (cpu.r32(0x44u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x22cu32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x110a537d); f_1107ed70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x110a5380; continue;
 }
 0x110a5380 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) | 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.eax)), 0x1u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a53a5; continue; }
  pc = 0x110a539e; continue;
 }
 0x110a539e => {
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | 0x1u32; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a53a5; continue;
 }
 0x110a53a5 => {
  { let v = 0x44bb8000u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a53b1); f_1107beb0(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a53b8); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a53d5; continue; }
  pc = 0x110a53c7; continue;
 }
 0x110a53c7 => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a53d3); f_110a01f0(cpu);
  pc = 0x110a53d7; continue;
 }
 0x110a53d5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a53d7; continue;
 }
 0x110a53d7 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a53e9); f_110a26b0(cpu);
  pc = 0x110a5499; continue;
 }
 0x110a53ee => {
  { cpu.sub32(cpu.r32(0x16cu32.wrapping_add(cpu.edi)), cpu.ebx); }
  if cpu.zf { pc = 0x110a5499; continue; }
  pc = 0x110a53fa; continue;
 }
 0x110a53fa => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v = 0xbu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.ebx = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1fcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r32(0x22cu32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a5461); f_11077bc0(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v = 0x1117a9e8u32; cpu.push(v); }
  cpu.push(0x110a5480); f_11001900(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x54u32.wrapping_add(cpu.edx)); cpu.push(0x110a5487); cpu.call(t);
  { let v = cpu.rf32(0x111a8218u32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x111a8210u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x234u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x110a5499; continue;
 }
 0x110a5499 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a54b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a54b0); }
 let mut pc: u32 = 0x110a54b0;
 loop { match pc {
 0x110a54b0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.esi)), 0x20u8); }
  if cpu.zf { pc = 0x110a550f; continue; }
  pc = 0x110a54b9; continue;
 }
 0x110a54b9 => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a54d7; continue; }
  pc = 0x110a54c8; continue;
 }
 0x110a54c8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x110a54d7; continue; }
  pc = 0x110a54cf; continue;
 }
 0x110a54cf => {
  { let v: u32 = cpu.ecx; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a54e1; continue;
 }
 0x110a54d7 => {
  { let v: u32 = 0x0u32; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a54e1; continue;
 }
 0x110a54e1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) | 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.eax)), cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a5504; continue; }
  pc = 0x110a54fe; continue;
 }
 0x110a54fe => {
  { let v: u32 = cpu.or32(cpu.r32(0x1f8u32.wrapping_add(cpu.eax)), cpu.ecx); cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a5504; continue;
 }
 0x110a5504 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a550d); f_110768b0(cpu);
  pc = 0x110a5529; continue;
 }
 0x110a550f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x110a5516); cpu.call(t);
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a551f); f_110768b0(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a5529; continue;
 }
 0x110a5529 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x110a553a); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5540); }
 let mut pc: u32 = 0x110a5540;
 loop { match pc {
 0x110a5540 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c823u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a5565); f_11118260(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x238u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x23cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x240u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x250u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x254u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x258u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x25cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x260u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x264u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x268u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x26cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x270u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x274u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x278u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x27cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1115579cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x110a56f6; continue; }
  pc = 0x110a55d8; continue;
 }
 0x110a55d8 => {
  { let v: u32 = 0x42700000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x280u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x154u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x158u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24cu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.eax as u8) & 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x41800000u32; cpu.w32(0x244u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.neg8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0xau32; cpu.w32(0x22cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax & 0x1f4u32; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x230u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x64u32); cpu.eax = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x430c0000u32; cpu.eax = v; }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = 0x50u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x248u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.ebx; cpu.w32(0x250u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x254u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x438c0000u32; cpu.w32(0x258u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x25cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x260u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x264u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x268u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x26cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x270u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x274u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x278u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x27cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ 0x4u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x200u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a56c4); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a56e2; continue; }
  pc = 0x110a56d4; continue;
 }
 0x110a56d4 => {
  { let v = 0x111a9818u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a56e0); f_110a01f0(cpu);
  pc = 0x110a56e4; continue;
 }
 0x110a56e2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a56e4; continue;
 }
 0x110a56e4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a56f6); f_110a26b0(cpu);
  pc = 0x110a56f6; continue;
 }
 0x110a56f6 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5710); }
 let mut pc: u32 = 0x110a5710;
 loop { match pc {
 0x110a5710 => {
  cpu.push(0x110a5715); f_110a5720(cpu);
  pc = 0x110a5750; continue;
 }
 0x110a5750 => {
  { let v = 0x110a5760u32; cpu.push(v); }
  cpu.push(0x110a575a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5720); }
 let mut pc: u32 = 0x110a5720;
 loop { match pc {
 0x110a5720 => {
  { let v = 0x1117aa04u32; cpu.push(v); }
  { let v = 0x1116f2b8u32; cpu.push(v); }
  { let v = 0x1116b60cu32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1117a9f8u32; cpu.push(v); }
  { let v: u32 = 0x111a8fb8u32; cpu.ecx = v; }
  cpu.push(0x110a5740); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5760); }
 let mut pc: u32 = 0x110a5760;
 loop { match pc {
 0x110a5760 => {
  { let v: u32 = 0x111a8fb8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5770); }
 let mut pc: u32 = 0x110a5770;
 loop { match pc {
 0x110a5770 => {
  cpu.push(0x110a5775); f_110a5780(cpu);
  pc = 0x110a57b0; continue;
 }
 0x110a57b0 => {
  { let v = 0x110a57c0u32; cpu.push(v); }
  cpu.push(0x110a57ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5780); }
 let mut pc: u32 = 0x110a5780;
 loop { match pc {
 0x110a5780 => {
  { let v = 0x1117aa3cu32; cpu.push(v); }
  { let v = 0x1116f2b8u32; cpu.push(v); }
  { let v = 0x1116b60cu32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1117aa2cu32; cpu.push(v); }
  { let v: u32 = 0x111a9128u32; cpu.ecx = v; }
  cpu.push(0x110a57a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a57c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a57c0); }
 let mut pc: u32 = 0x110a57c0;
 loop { match pc {
 0x110a57c0 => {
  { let v: u32 = 0x111a9128u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a57d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a57d0); }
 let mut pc: u32 = 0x110a57d0;
 loop { match pc {
 0x110a57d0 => {
  cpu.push(0x110a57d5); f_110a57e0(cpu);
  pc = 0x110a5810; continue;
 }
 0x110a5810 => {
  { let v = 0x110a5820u32; cpu.push(v); }
  cpu.push(0x110a581a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a57e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a57e0); }
 let mut pc: u32 = 0x110a57e0;
 loop { match pc {
 0x110a57e0 => {
  { let v = 0x1117aa88u32; cpu.push(v); }
  { let v = 0x1117aa7cu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1117aa6cu32; cpu.push(v); }
  { let v: u32 = 0x111a99d8u32; cpu.ecx = v; }
  cpu.push(0x110a5800); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5820); }
 let mut pc: u32 = 0x110a5820;
 loop { match pc {
 0x110a5820 => {
  { let v: u32 = 0x111a99d8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5830); }
 let mut pc: u32 = 0x110a5830;
 loop { match pc {
 0x110a5830 => {
  cpu.push(0x110a5835); f_110a5840(cpu);
  pc = 0x110a5870; continue;
 }
 0x110a5870 => {
  { let v = 0x110a5880u32; cpu.push(v); }
  cpu.push(0x110a587a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5840); }
 let mut pc: u32 = 0x110a5840;
 loop { match pc {
 0x110a5840 => {
  { let v = 0x234u32; cpu.push(v); }
  { let v = 0x110a58a0u32; cpu.push(v); }
  { let v = 0x1117a558u32; cpu.push(v); }
  { let v = 0x11173e7cu32; cpu.push(v); }
  { let v = 0x1117aaccu32; cpu.push(v); }
  { let v = 0x1117aac0u32; cpu.push(v); }
  { let v: u32 = 0x111a96f8u32; cpu.ecx = v; }
  cpu.push(0x110a5868); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5880); }
 let mut pc: u32 = 0x110a5880;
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
 0x110a5880 => {
  { let v: u8 = cpu.r8(0x111a8ab9u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a589e; continue; }
  pc = 0x110a588c; continue;
 }
 0x110a588c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8ab9u32, v); }
  { let v: u32 = 0x111a96f8u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a589e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a58a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a58a0); }
 let mut pc: u32 = 0x110a58a0;
 loop { match pc {
 0x110a58a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c83bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x234u32; cpu.push(v); }
  cpu.push(0x110a58c0); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a58e9; continue; }
  pc = 0x110a58d3; continue;
 }
 0x110a58d3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a58da); f_110a6690(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a58e9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5900); }
 let mut pc: u32 = 0x110a5900;
 loop { match pc {
 0x110a5900 => {
  { let v: u32 = 0x111a96f8u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5910); }
 let mut pc: u32 = 0x110a5910;
 loop { match pc {
 0x110a5910 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a594c; continue; }
  pc = 0x110a5926; continue;
 }
 0x110a5926 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110a594c; continue; }
  pc = 0x110a592d; continue;
 }
 0x110a592d => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110a5940; continue; }
  pc = 0x110a5931; continue;
 }
 0x110a5931 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a593d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a5940; continue;
 }
 0x110a5940 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a5948); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a5960; continue;
 }
 0x110a594c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a5958); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110a5960; continue;
 }
 0x110a5960 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x22cu32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110a5986; continue; }
  pc = 0x110a596a; continue;
 }
 0x110a596a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a5973); f_11116d20(cpu);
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
 0x110a5986 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a59e1; continue; }
  pc = 0x110a598c; continue;
 }
 0x110a598c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110a5a21; continue; }
  pc = 0x110a5994; continue;
 }
 0x110a5994 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a599b); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110a59e1; continue; }
  pc = 0x110a59a3; continue;
 }
 0x110a59a3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110a59e1; continue; }
  pc = 0x110a59ac; continue;
 }
 0x110a59ac => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110a59c8; continue; }
  pc = 0x110a59b8; continue;
 }
 0x110a59b8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a59b8; continue; }
  pc = 0x110a59c8; continue;
 }
 0x110a59c8 => {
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
 0x110a59e1 => {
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
  cpu.push(0x110a59fb); f_11116d20(cpu);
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
  pc = 0x110a5a21; continue;
 }
 0x110a5a21 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5a30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5a30); }
 let mut pc: u32 = 0x110a5a30;
 loop { match pc {
 0x110a5a30 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c8adu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x64u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x230u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a5e74; continue; }
  pc = 0x110a5a78; continue;
 }
 0x110a5a78 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x230u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a5b36; continue; }
  pc = 0x110a5a95; continue;
 }
 0x110a5a95 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a5b36; continue; }
  pc = 0x110a5aa0; continue;
 }
 0x110a5aa0 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a5ab3; continue; }
  pc = 0x110a5aa4; continue;
 }
 0x110a5aa4 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a5ab0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a5ab3; continue;
 }
 0x110a5ab3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a5abb); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x110a5e74; continue; }
  pc = 0x110a5ac7; continue;
 }
 0x110a5ac7 => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x110a5bcc; continue; }
  pc = 0x110a5ad1; continue;
 }
 0x110a5ad1 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a5ad8); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a5af8; continue; }
  pc = 0x110a5aea; continue;
 }
 0x110a5aea => {
  { let v = 0x111a8fb8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a5af6); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110a5af8; continue;
 }
 0x110a5af8 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp | 0xffffffffu32; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebp; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a5b5d; continue; }
  pc = 0x110a5b06; continue;
 }
 0x110a5b06 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110a5b0d); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a5b4a; continue; }
  pc = 0x110a5b25; continue;
 }
 0x110a5b25 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a5b32); f_11028fc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x110a5b4c; continue;
 }
 0x110a5b36 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a5b42); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a5e74; continue;
 }
 0x110a5b4a => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110a5b4c; continue;
 }
 0x110a5b4c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a5b5d); f_11028600(cpu);
  pc = 0x110a5b5d; continue;
 }
 0x110a5b5d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a5b67); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x110a5b80; continue; }
  pc = 0x110a5b77; continue;
 }
 0x110a5b77 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a5b80); f_11028600(cpu);
  pc = 0x110a5b80; continue;
 }
 0x110a5b80 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a5b94; continue; }
  pc = 0x110a5b8a; continue;
 }
 0x110a5b8a => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a5b94); f_11028600(cpu);
  pc = 0x110a5b94; continue;
 }
 0x110a5b94 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110a5ba9); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a5bbd); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a5bc7); f_110a21f0(cpu);
  pc = 0x110a5e74; continue;
 }
 0x110a5bcc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a5bd2); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x110a5bdd); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110a5c7c; continue; }
  pc = 0x110a5be8; continue;
 }
 0x110a5be8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x110a5c4a); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a5c51); f_1107ea00(cpu);
  pc = 0x110a5c51; continue;
 }
 0x110a5c51 => {
  { let v = 0x1ccu32; cpu.push(v); }
  cpu.push(0x110a5c5b); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x3u32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a5c80; continue; }
  pc = 0x110a5c71; continue;
 }
 0x110a5c71 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a5c78); f_1102a360(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a5c82; continue;
 }
 0x110a5c7c => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x110a5c51; continue;
 }
 0x110a5c80 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110a5c82; continue;
 }
 0x110a5c82 => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x110a5caf); cpu.call(t);
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if cpu.zf { pc = 0x110a5cc3; continue; }
  pc = 0x110a5cb5; continue;
 }
 0x110a5cb5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = 0x1117aaf4u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x110a5cc1); cpu.call(t);
  pc = 0x110a5ccf; continue;
 }
 0x110a5cc3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1117aae0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x110a5ccf); cpu.call(t);
  pc = 0x110a5ccf; continue;
 }
 0x110a5ccf => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a5cd6); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0x4u32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a5cfa; continue; }
  pc = 0x110a5cec; continue;
 }
 0x110a5cec => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a5cf8); f_110a01f0(cpu);
  pc = 0x110a5cfc; continue;
 }
 0x110a5cfa => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a5cfc; continue;
 }
 0x110a5cfc => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116b5c4u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a5d15); f_1102bc40(cpu);
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if cpu.zf { pc = 0x110a5d2e; continue; }
  pc = 0x110a5d19; continue;
 }
 0x110a5d19 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x16cu32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x40u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110a5d2e; continue;
 }
 0x110a5d2e => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a5d35); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0x5u32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a5d59; continue; }
  pc = 0x110a5d4b; continue;
 }
 0x110a5d4b => {
  { let v = 0x111a8fb8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a5d57); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110a5d59; continue;
 }
 0x110a5d59 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a5daf; continue; }
  pc = 0x110a5d68; continue;
 }
 0x110a5d68 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110a5d6f); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x6u32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a5d98; continue; }
  pc = 0x110a5d87; continue;
 }
 0x110a5d87 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a5d94); f_11028fc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x110a5d9a; continue;
 }
 0x110a5d98 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110a5d9a; continue;
 }
 0x110a5d9a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a5daf); f_11028600(cpu);
  pc = 0x110a5daf; continue;
 }
 0x110a5daf => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a5db9); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x7u32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x110a5dd2; continue; }
  pc = 0x110a5dc9; continue;
 }
 0x110a5dc9 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a5dd2); f_11028600(cpu);
  pc = 0x110a5dd2; continue;
 }
 0x110a5dd2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a5de7; continue; }
  pc = 0x110a5ddc; continue;
 }
 0x110a5ddc => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a5de7); f_11028600(cpu);
  pc = 0x110a5de7; continue;
 }
 0x110a5de7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110a5dfc); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a5e13); f_11006f10(cpu);
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v = 0x0u32; cpu.push(v); }
  if cpu.zf { pc = 0x110a5e53; continue; }
  pc = 0x110a5e19; continue;
 }
 0x110a5e19 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x40800000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a5e28); f_110a26b0(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a5e2f); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x8u32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a5e5c; continue; }
  pc = 0x110a5e45; continue;
 }
 0x110a5e45 => {
  { let v = 0x111943d8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a5e51); f_110a01f0(cpu);
  pc = 0x110a5e5e; continue;
 }
 0x110a5e53 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x110a5e6f; continue;
 }
 0x110a5e5c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a5e5e; continue;
 }
 0x110a5e5e => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x40000000u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x110a5e6f; continue;
 }
 0x110a5e6f => {
  cpu.push(0x110a5e74); f_110a26b0(cpu);
  pc = 0x110a5e74; continue;
 }
 0x110a5e74 => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x70u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a5e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a5e90); }
 let mut pc: u32 = 0x110a5e90;
 loop { match pc {
 0x110a5e90 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c91au32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x74u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a5f20; continue; }
  pc = 0x110a5ec0; continue;
 }
 0x110a5ec0 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a5f20; continue; }
  pc = 0x110a5ec6; continue;
 }
 0x110a5ec6 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a5ece); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a5ed5); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a65d4; continue; }
  pc = 0x110a5edf; continue;
 }
 0x110a5edf => {
  { cpu.sub32(cpu.esi, cpu.r32(0x112cd7bcu32)); }
  if cpu.zf { pc = 0x110a65d4; continue; }
  pc = 0x110a5eeb; continue;
 }
 0x110a5eeb => {
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x110a5efb); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a5f35; continue; }
  pc = 0x110a5f08; continue;
 }
 0x110a5f08 => {
  { let v = 0x1117ab08u32; cpu.push(v); }
  { let v = 0x11170a60u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a5f18); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a65d4; continue;
 }
 0x110a5f20 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a5f2d); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a65d4; continue;
 }
 0x110a5f35 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196a80u32); cpu.push(0x110a5f3f); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a5f48); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x110a5f53); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a6007; continue; }
  pc = 0x110a5f5e; continue;
 }
 0x110a5f5e => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x111ad0a8u32; cpu.ecx = v; }
  cpu.push(0x110a5fa3); f_110b5f50(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153204u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a60d3; continue;
 }
 0x110a6007 => {
  { let v: u32 = 0x50u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x44u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153204u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  pc = 0x110a60d3; continue;
 }
 0x110a60d3 => {
  { let v: u32 = 0x8cu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x110a60f5); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a61aa; continue; }
  pc = 0x110a6100; continue;
 }
 0x110a6100 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x64u32; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x10u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x410u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx ^ cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x80u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx ^ cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x410u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x834u32; cpu.ebx = v; }
  pc = 0x110a6142; continue;
 }
 0x110a613e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  pc = 0x110a6142; continue;
 }
 0x110a6142 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ebp = v; }
  { let v = cpu.rf32(0xfffff858u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x111531fcu32); cpu.set_st(0, v); }
  cpu.push(0x110a615e); f_11139dc4(cpu);
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffff804u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1)), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x840u32); }
  if (cpu.sf != cpu.of) { pc = 0x110a613e; continue; }
  pc = 0x110a6175; continue;
 }
 0x110a6175 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xa0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xa4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.edx), v); }
  pc = 0x110a61aa; continue;
 }
 0x110a61aa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a61b0); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a9008u32; cpu.push(v); }
  cpu.push(0x110a61bb); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a623f; continue; }
  pc = 0x110a61c2; continue;
 }
 0x110a61c2 => {
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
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
  { let a = cpu.st(0); let b = cpu.rf32(0x11153390u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a61f8; continue; }
  pc = 0x110a61f0; continue;
 }
 0x110a61f0 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x11153390u32); cpu.fpush(v); }
  pc = 0x110a61f8; continue;
 }
 0x110a61f8 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x194u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x110a623f; continue;
 }
 0x110a623f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a6245); f_1108a220(cpu);
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x110a6263); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x22cu32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a62dd; continue; }
  pc = 0x110a6289; continue;
 }
 0x110a6289 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a62dd; continue; }
  pc = 0x110a6290; continue;
 }
 0x110a6290 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a6296); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112b6230u32; cpu.push(v); }
  cpu.push(0x110a62a1); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a62dd; continue; }
  pc = 0x110a62a8; continue;
 }
 0x110a62a8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a62b1); f_11001fa0(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a62be); f_11001900(cpu);
  cpu.push(0x110a62c3); f_1108a840(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a62dd; continue; }
  pc = 0x110a62ca; continue;
 }
 0x110a62ca => {
  { let v = 0x1116e264u32; cpu.push(v); }
  { let v = 0x1116e258u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110a62da); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a62dd; continue;
 }
 0x110a62dd => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x110a63d9; continue; }
  pc = 0x110a62e7; continue;
 }
 0x110a62e7 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a62ee); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a6310; continue; }
  pc = 0x110a6302; continue;
 }
 0x110a6302 => {
  { let v = 0x111a9128u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a630e); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110a6310; continue;
 }
 0x110a6310 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebp | 0xffffffffu32; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a6364; continue; }
  pc = 0x110a6321; continue;
 }
 0x110a6321 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110a6328); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a6351; continue; }
  pc = 0x110a6340; continue;
 }
 0x110a6340 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a634d); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110a6353; continue;
 }
 0x110a6351 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110a6353; continue;
 }
 0x110a6353 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110a6364); f_11028600(cpu);
  pc = 0x110a6364; continue;
 }
 0x110a6364 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x64u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a636e); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x110a638a; continue; }
  pc = 0x110a6381; continue;
 }
 0x110a6381 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a638a); f_11028600(cpu);
  pc = 0x110a638a; continue;
 }
 0x110a638a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a639e; continue; }
  pc = 0x110a6394; continue;
 }
 0x110a6394 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a639e); f_11028600(cpu);
  pc = 0x110a639e; continue;
 }
 0x110a639e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110a63b3); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a63ca); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a63d4); f_110a21f0(cpu);
  pc = 0x110a65d4; continue;
 }
 0x110a63d9 => {
  { let v = 0x1ccu32; cpu.push(v); }
  cpu.push(0x110a63e3); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x3u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a6404; continue; }
  pc = 0x110a63f9; continue;
 }
 0x110a63f9 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a6400); f_1102a360(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110a6406; continue;
 }
 0x110a6404 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110a6406; continue;
 }
 0x110a6406 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebp | 0xffffffffu32; cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x98u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x110a642c); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a6432); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x110a643d); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a6452; continue; }
  pc = 0x110a6444; continue;
 }
 0x110a6444 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x1117aaf4u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x110a6450); cpu.call(t);
  pc = 0x110a645e; continue;
 }
 0x110a6452 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = 0x1117aae0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x110a645e); cpu.call(t);
  pc = 0x110a645e; continue;
 }
 0x110a645e => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a6465); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x4u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a6489; continue; }
  pc = 0x110a647b; continue;
 }
 0x110a647b => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a6487); f_110a01f0(cpu);
  pc = 0x110a648b; continue;
 }
 0x110a6489 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a648b; continue;
 }
 0x110a648b => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116b5c4u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x98u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a64a1); f_1102bc40(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a64a8); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x5u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a64ce; continue; }
  pc = 0x110a64be; continue;
 }
 0x110a64be => {
  { let v = 0x111a9128u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a64ca); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110a64d0; continue;
 }
 0x110a64ce => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110a64d0; continue;
 }
 0x110a64d0 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a6521; continue; }
  pc = 0x110a64de; continue;
 }
 0x110a64de => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110a64e5); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x6u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a650e; continue; }
  pc = 0x110a64fd; continue;
 }
 0x110a64fd => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a650a); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110a6510; continue;
 }
 0x110a650e => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110a6510; continue;
 }
 0x110a6510 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110a6521); f_11028600(cpu);
  pc = 0x110a6521; continue;
 }
 0x110a6521 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a652b); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x7u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if !cpu.zf { pc = 0x110a6547; continue; }
  pc = 0x110a653e; continue;
 }
 0x110a653e => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a6547); f_11028600(cpu);
  pc = 0x110a6547; continue;
 }
 0x110a6547 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a655b; continue; }
  pc = 0x110a6551; continue;
 }
 0x110a6551 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a655b); f_11028600(cpu);
  pc = 0x110a655b; continue;
 }
 0x110a655b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110a6570); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.edi))); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x8u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a6593; continue; }
  pc = 0x110a6586; continue;
 }
 0x110a6586 => {
  cpu.push(0x110a658b); f_11006d80(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a6593; continue;
 }
 0x110a6593 => {
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a65a3); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a65a9); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x110a65b4); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = 0x0u32; cpu.push(v); }
  if cpu.zf { pc = 0x110a65c4; continue; }
  pc = 0x110a65bd; continue;
 }
 0x110a65bd => {
  { let v = 0x3fe00000u32; cpu.push(v); }
  pc = 0x110a65ca; continue;
 }
 0x110a65c4 => {
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110a65ca; continue;
 }
 0x110a65ca => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a65d4); f_110a26b0(cpu);
  pc = 0x110a65d4; continue;
 }
 0x110a65d4 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a65f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a65f0); }
 let mut pc: u32 = 0x110a65f0;
 loop { match pc {
 0x110a65f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a662b; continue; }
  pc = 0x110a6605; continue;
 }
 0x110a6605 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a662b; continue; }
  pc = 0x110a660c; continue;
 }
 0x110a660c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a661f; continue; }
  pc = 0x110a6610; continue;
 }
 0x110a6610 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a661c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a661f; continue;
 }
 0x110a661f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a6627); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a663c; continue;
 }
 0x110a662b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a6637); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110a663c; continue;
 }
 0x110a663c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a6642); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x110a664d); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a6674; continue; }
  pc = 0x110a6654; continue;
 }
 0x110a6654 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u8 = cpu.and8(((cpu.eax >> 8) as u8), 0xbfu8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x2u32; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x110a6674); cpu.call(t);
  pc = 0x110a6674; continue;
 }
 0x110a6674 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x230u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6690); }
 let mut pc: u32 = 0x110a6690;
 loop { match pc {
 0x110a6690 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c951u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a66b5); f_11118260(cpu);
  { let v: u32 = 0x22cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a66d4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1115581cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a6765; continue; }
  pc = 0x110a66ef; continue;
 }
 0x110a66ef => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x110a6730; continue; }
  pc = 0x110a66f5; continue;
 }
 0x110a66f5 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a66fc); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a671a; continue; }
  pc = 0x110a670c; continue;
 }
 0x110a670c => {
  { let v = 0x11193d48u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a6718); f_110a01f0(cpu);
  pc = 0x110a671c; continue;
 }
 0x110a671a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a671c; continue;
 }
 0x110a671c => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a6730); f_110a26b0(cpu);
  pc = 0x110a6730; continue;
 }
 0x110a6730 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x230u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx ^ 0x4u32; cpu.edx = v; }
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  { let v: u32 = cpu.edx; cpu.w32(0x200u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x110a6765; continue; }
  pc = 0x110a674c; continue;
 }
 0x110a674c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1117ab24u32; cpu.push(v); }
  cpu.push(0x110a6757); f_1108b460(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1117aae0u32; cpu.push(v); }
  cpu.push(0x110a6762); f_1108b460(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110a6765; continue;
 }
 0x110a6765 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6780); }
 let mut pc: u32 = 0x110a6780;
 loop { match pc {
 0x110a6780 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110a6788); f_110a67a0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x110a6798; continue; }
  pc = 0x110a678f; continue;
 }
 0x110a678f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a6795); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110a6798; continue;
 }
 0x110a6798 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a67a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a67a0); }
 let mut pc: u32 = 0x110a67a0;
 loop { match pc {
 0x110a67a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c968u32; cpu.push(v); }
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
  if cpu.zf { pc = 0x110a67ff; continue; }
  pc = 0x110a67d0; continue;
 }
 0x110a67d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x110a67f5; continue; }
  pc = 0x110a67d9; continue;
 }
 0x110a67d9 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a67f5; continue; }
  pc = 0x110a67dd; continue;
 }
 0x110a67dd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a67ec; continue; }
  pc = 0x110a67e3; continue;
 }
 0x110a67e3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a67e9); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a67ec; continue;
 }
 0x110a67ec => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a67f2); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a67f5; continue;
 }
 0x110a67f5 => {
  { let v: u32 = 0x0u32; cpu.w32(0x22cu32.wrapping_add(cpu.edi), v); }
  pc = 0x110a67ff; continue;
 }
 0x110a67ff => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a680e); f_11118550(cpu);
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
pub fn f_110a6820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6820); }
 let mut pc: u32 = 0x110a6820;
 loop { match pc {
 0x110a6820 => {
  cpu.push(0x110a6825); f_110a6830(cpu);
  pc = 0x110a6860; continue;
 }
 0x110a6860 => {
  { let v = 0x110a6870u32; cpu.push(v); }
  cpu.push(0x110a686a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6830); }
 let mut pc: u32 = 0x110a6830;
 loop { match pc {
 0x110a6830 => {
  { let v = 0x1a0u32; cpu.push(v); }
  { let v = 0x110a6890u32; cpu.push(v); }
  { let v = 0x1117a580u32; cpu.push(v); }
  { let v = 0x1116f1f4u32; cpu.push(v); }
  { let v = 0x1117ab58u32; cpu.push(v); }
  { let v = 0x1117ab40u32; cpu.push(v); }
  { let v: u32 = 0x111a9008u32; cpu.ecx = v; }
  cpu.push(0x110a6858); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6870); }
 let mut pc: u32 = 0x110a6870;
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
 0x110a6870 => {
  { let v: u8 = cpu.r8(0x111a8ab8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a688e; continue; }
  pc = 0x110a687c; continue;
 }
 0x110a687c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8ab8u32, v); }
  { let v: u32 = 0x111a9008u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a688e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6890); }
 let mut pc: u32 = 0x110a6890;
 loop { match pc {
 0x110a6890 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c98bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1a0u32; cpu.push(v); }
  cpu.push(0x110a68b0); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a68d9; continue; }
  pc = 0x110a68c3; continue;
 }
 0x110a68c3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a68ca); f_110a6900(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a68d9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a68f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a68f0); }
 let mut pc: u32 = 0x110a68f0;
 loop { match pc {
 0x110a68f0 => {
  { let v: u32 = 0x111a9008u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6900); }
 let mut pc: u32 = 0x110a6900;
 loop { match pc {
 0x110a6900 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c9a8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a6924); f_11074900(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x194u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x198u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x19cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x111558a8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a694d); f_1108a150(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x194u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x19cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x198u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6990); }
 let mut pc: u32 = 0x110a6990;
 loop { match pc {
 0x110a6990 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a69d0; continue; }
  pc = 0x110a69a8; continue;
 }
 0x110a69a8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a69d0; continue; }
  pc = 0x110a69af; continue;
 }
 0x110a69af => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a69c2; continue; }
  pc = 0x110a69b3; continue;
 }
 0x110a69b3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a69bf); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a69c2; continue;
 }
 0x110a69c2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a69ca); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110a69e7; continue;
 }
 0x110a69d0 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a69dc); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a69e7; continue;
 }
 0x110a69e7 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110a69f6); f_1108a150(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x194u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x198u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x19cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x194u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110a6a72; continue; }
  pc = 0x110a6a36; continue;
 }
 0x110a6a36 => {
  { let v = cpu.rf32(0x198u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110a6a72; continue; }
  pc = 0x110a6a49; continue;
 }
 0x110a6a49 => {
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v = cpu.rf32(0x19cu32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110a6a6a; continue; }
  pc = 0x110a6a62; continue;
 }
 0x110a6a62 => {
  { let v = cpu.rf32(0x11153234u32); cpu.fpush(v); }
  pc = 0x110a6ade; continue;
 }
 0x110a6a6a => {
  { let v = cpu.rf32(0x11153230u32); cpu.fpush(v); }
  pc = 0x110a6ade; continue;
 }
 0x110a6a72 => {
  { let v = cpu.rf32(0x198u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x194u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a6a99; continue; }
  pc = 0x110a6a93; continue;
 }
 0x110a6a93 => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  pc = 0x110a6a99; continue;
 }
 0x110a6a99 => {
  { let v = cpu.rf32(0x198u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x194u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x19cu32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(3) * cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(3) + cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110a6ade; continue; }
  pc = 0x110a6ad8; continue;
 }
 0x110a6ad8 => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  pc = 0x110a6ade; continue;
 }
 0x110a6ade => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x110a6b10); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6b20); }
 let mut pc: u32 = 0x110a6b20;
 loop { match pc {
 0x110a6b20 => {
  cpu.push(0x110a6b25); f_110a6b30(cpu);
  pc = 0x110a6b50; continue;
 }
 0x110a6b50 => {
  { let v = 0x110a6b60u32; cpu.push(v); }
  cpu.push(0x110a6b5a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6b30); }
 let mut pc: u32 = 0x110a6b30;
 loop { match pc {
 0x110a6b30 => {
  { let v = 0x1117ab74u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1117ab6cu32; cpu.push(v); }
  { let v: u32 = 0x111a9358u32; cpu.ecx = v; }
  cpu.push(0x110a6b4a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6b60); }
 let mut pc: u32 = 0x110a6b60;
 loop { match pc {
 0x110a6b60 => {
  { let v: u32 = 0x111a9358u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6b70); }
 let mut pc: u32 = 0x110a6b70;
 loop { match pc {
 0x110a6b70 => {
  cpu.push(0x110a6b75); f_110a6b80(cpu);
  pc = 0x110a6bb0; continue;
 }
 0x110a6bb0 => {
  { let v = 0x110a6bc0u32; cpu.push(v); }
  cpu.push(0x110a6bba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6b80); }
 let mut pc: u32 = 0x110a6b80;
 loop { match pc {
 0x110a6b80 => {
  { let v = 0x1117abb0u32; cpu.push(v); }
  { let v = 0x1116b390u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b388u32; cpu.push(v); }
  { let v: u32 = 0x111a9088u32; cpu.ecx = v; }
  cpu.push(0x110a6ba0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6bc0); }
 let mut pc: u32 = 0x110a6bc0;
 loop { match pc {
 0x110a6bc0 => {
  { let v: u32 = 0x111a9088u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6bd0); }
 let mut pc: u32 = 0x110a6bd0;
 loop { match pc {
 0x110a6bd0 => {
  cpu.push(0x110a6bd5); f_110a6be0(cpu);
  pc = 0x110a6c10; continue;
 }
 0x110a6c10 => {
  { let v = 0x110a6c20u32; cpu.push(v); }
  cpu.push(0x110a6c1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6be0); }
 let mut pc: u32 = 0x110a6be0;
 loop { match pc {
 0x110a6be0 => {
  { let v = 0x1117abf8u32; cpu.push(v); }
  { let v = 0x1117abecu32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11173094u32; cpu.push(v); }
  { let v: u32 = 0x111a9a28u32; cpu.ecx = v; }
  cpu.push(0x110a6c00); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6c20); }
 let mut pc: u32 = 0x110a6c20;
 loop { match pc {
 0x110a6c20 => {
  { let v: u32 = 0x111a9a28u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6c30); }
 let mut pc: u32 = 0x110a6c30;
 loop { match pc {
 0x110a6c30 => {
  cpu.push(0x110a6c35); f_110a6c40(cpu);
  pc = 0x110a6c70; continue;
 }
 0x110a6c70 => {
  { let v = 0x110a6c80u32; cpu.push(v); }
  cpu.push(0x110a6c7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6c40); }
 let mut pc: u32 = 0x110a6c40;
 loop { match pc {
 0x110a6c40 => {
  { let v = 0x1117ac2cu32; cpu.push(v); }
  { let v = 0x11171c58u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11170d0cu32; cpu.push(v); }
  { let v: u32 = 0x111a9908u32; cpu.ecx = v; }
  cpu.push(0x110a6c60); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6c80); }
 let mut pc: u32 = 0x110a6c80;
 loop { match pc {
 0x110a6c80 => {
  { let v: u32 = 0x111a9908u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6c90); }
 let mut pc: u32 = 0x110a6c90;
 loop { match pc {
 0x110a6c90 => {
  cpu.push(0x110a6c95); f_110a6ca0(cpu);
  pc = 0x110a6cd0; continue;
 }
 0x110a6cd0 => {
  { let v = 0x110a6ce0u32; cpu.push(v); }
  cpu.push(0x110a6cda); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6ca0); }
 let mut pc: u32 = 0x110a6ca0;
 loop { match pc {
 0x110a6ca0 => {
  { let v = 0x1117ac6cu32; cpu.push(v); }
  { let v = 0x1116eec0u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116b9d4u32; cpu.push(v); }
  { let v: u32 = 0x111a98b8u32; cpu.ecx = v; }
  cpu.push(0x110a6cc0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6ce0); }
 let mut pc: u32 = 0x110a6ce0;
 loop { match pc {
 0x110a6ce0 => {
  { let v: u32 = 0x111a98b8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6cf0); }
 let mut pc: u32 = 0x110a6cf0;
 loop { match pc {
 0x110a6cf0 => {
  cpu.push(0x110a6cf5); f_110a6d00(cpu);
  pc = 0x110a6d30; continue;
 }
 0x110a6d30 => {
  { let v = 0x110a6d40u32; cpu.push(v); }
  cpu.push(0x110a6d3a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6d00); }
 let mut pc: u32 = 0x110a6d00;
 loop { match pc {
 0x110a6d00 => {
  { let v = 0x1117aca0u32; cpu.push(v); }
  { let v = 0x1117ac98u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117ac94u32; cpu.push(v); }
  { let v: u32 = 0x111a93a8u32; cpu.ecx = v; }
  cpu.push(0x110a6d20); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6d40); }
 let mut pc: u32 = 0x110a6d40;
 loop { match pc {
 0x110a6d40 => {
  { let v: u32 = 0x111a93a8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6d50); }
 let mut pc: u32 = 0x110a6d50;
 loop { match pc {
 0x110a6d50 => {
  cpu.push(0x110a6d55); f_110a6d60(cpu);
  pc = 0x110a6d90; continue;
 }
 0x110a6d90 => {
  { let v = 0x110a6da0u32; cpu.push(v); }
  cpu.push(0x110a6d9a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6d60); }
 let mut pc: u32 = 0x110a6d60;
 loop { match pc {
 0x110a6d60 => {
  { let v = 0x1117ace0u32; cpu.push(v); }
  { let v = 0x1117acd4u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x11172b68u32; cpu.push(v); }
  { let v: u32 = 0x111a9b98u32; cpu.ecx = v; }
  cpu.push(0x110a6d80); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6da0); }
 let mut pc: u32 = 0x110a6da0;
 loop { match pc {
 0x110a6da0 => {
  { let v: u32 = 0x111a9b98u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6db0); }
 let mut pc: u32 = 0x110a6db0;
 loop { match pc {
 0x110a6db0 => {
  cpu.push(0x110a6db5); f_110a6dc0(cpu);
  pc = 0x110a6df0; continue;
 }
 0x110a6df0 => {
  { let v = 0x110a6e00u32; cpu.push(v); }
  cpu.push(0x110a6dfa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6dc0); }
 let mut pc: u32 = 0x110a6dc0;
 loop { match pc {
 0x110a6dc0 => {
  { let v = 0x1117ad18u32; cpu.push(v); }
  { let v = 0x1117ad08u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11172b14u32; cpu.push(v); }
  { let v: u32 = 0x111a9988u32; cpu.ecx = v; }
  cpu.push(0x110a6de0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6e00); }
 let mut pc: u32 = 0x110a6e00;
 loop { match pc {
 0x110a6e00 => {
  { let v: u32 = 0x111a9988u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6e10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6e10); }
 let mut pc: u32 = 0x110a6e10;
 loop { match pc {
 0x110a6e10 => {
  cpu.push(0x110a6e15); f_110a6e20(cpu);
  pc = 0x110a6e50; continue;
 }
 0x110a6e50 => {
  { let v = 0x110a6e60u32; cpu.push(v); }
  cpu.push(0x110a6e5a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6e20); }
 let mut pc: u32 = 0x110a6e20;
 loop { match pc {
 0x110a6e20 => {
  { let v = 0x1117ada0u32; cpu.push(v); }
  { let v = 0x1117ad94u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117ad88u32; cpu.push(v); }
  { let v: u32 = 0x111a93f8u32; cpu.ecx = v; }
  cpu.push(0x110a6e40); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6e60); }
 let mut pc: u32 = 0x110a6e60;
 loop { match pc {
 0x110a6e60 => {
  { let v: u32 = 0x111a93f8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6e70); }
 let mut pc: u32 = 0x110a6e70;
 loop { match pc {
 0x110a6e70 => {
  cpu.push(0x110a6e75); f_110a6e80(cpu);
  pc = 0x110a6eb0; continue;
 }
 0x110a6eb0 => {
  { let v = 0x110a6ec0u32; cpu.push(v); }
  cpu.push(0x110a6eba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6e80); }
 let mut pc: u32 = 0x110a6e80;
 loop { match pc {
 0x110a6e80 => {
  { let v = 0x1117ade4u32; cpu.push(v); }
  { let v = 0x1117add8u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116fc1cu32; cpu.push(v); }
  { let v: u32 = 0x111a8cd8u32; cpu.ecx = v; }
  cpu.push(0x110a6ea0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6ec0); }
 let mut pc: u32 = 0x110a6ec0;
 loop { match pc {
 0x110a6ec0 => {
  { let v: u32 = 0x111a8cd8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6ed0); }
 let mut pc: u32 = 0x110a6ed0;
 loop { match pc {
 0x110a6ed0 => {
  cpu.push(0x110a6ed5); f_110a6ee0(cpu);
  pc = 0x110a6f10; continue;
 }
 0x110a6f10 => {
  { let v = 0x110a6f20u32; cpu.push(v); }
  cpu.push(0x110a6f1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6ee0); }
 let mut pc: u32 = 0x110a6ee0;
 loop { match pc {
 0x110a6ee0 => {
  { let v = 0x1c0u32; cpu.push(v); }
  { let v = 0x110a6f40u32; cpu.push(v); }
  { let v = 0x1117a590u32; cpu.push(v); }
  { let v = 0x1116f1f4u32; cpu.push(v); }
  { let v = 0x1117ae34u32; cpu.push(v); }
  { let v = 0x1117ae2cu32; cpu.push(v); }
  { let v: u32 = 0x111a9248u32; cpu.ecx = v; }
  cpu.push(0x110a6f08); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6f20); }
 let mut pc: u32 = 0x110a6f20;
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
 0x110a6f20 => {
  { let v: u8 = cpu.r8(0x111a8ac0u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a6f3e; continue; }
  pc = 0x110a6f2c; continue;
 }
 0x110a6f2c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8ac0u32, v); }
  { let v: u32 = 0x111a9248u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a6f3e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6f40); }
 let mut pc: u32 = 0x110a6f40;
 loop { match pc {
 0x110a6f40 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114c9cbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1c0u32; cpu.push(v); }
  cpu.push(0x110a6f60); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a6f89; continue; }
  pc = 0x110a6f73; continue;
 }
 0x110a6f73 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a6f7a); f_110a6fb0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a6f89 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6fa0); }
 let mut pc: u32 = 0x110a6fa0;
 loop { match pc {
 0x110a6fa0 => {
  { let v: u32 = 0x111a9248u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a6fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a6fb0); }
 let mut pc: u32 = 0x110a6fb0;
 loop { match pc {
 0x110a6fb0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114ca47u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a6fd7); f_11074900(cpu);
  { let v: u32 = 0x19cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a6ff0); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1a0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a700f); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1a8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a702e); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1acu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a704d); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1b0u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110a706c); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1b4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a708b); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x11155918u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u8 = 0x6u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a7278; continue; }
  pc = 0x110a70ab; continue;
 }
 0x110a70ab => {
  { let v: u32 = 0x1117ae44u32; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a70d5; continue; }
  pc = 0x110a70ba; continue;
 }
 0x110a70ba => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a70c4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110a7187; continue;
 }
 0x110a70d5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110a713b; continue; }
  pc = 0x110a70db; continue;
 }
 0x110a70db => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1117ae44u32); }
  if cpu.zf { pc = 0x110a7187; continue; }
  pc = 0x110a70e7; continue;
 }
 0x110a70e7 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a70ee); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1117ae44u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110a713b; continue; }
  pc = 0x110a70f9; continue;
 }
 0x110a70f9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x1117ae44u32); }
  if cpu.cf { pc = 0x110a713b; continue; }
  pc = 0x110a7106; continue;
 }
 0x110a7106 => {
  { let v: u8 = cpu.r8(0x1117ae44u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1117ae44u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110a712c; continue; }
  pc = 0x110a7119; continue;
 }
 0x110a7119 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1117ae44u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a7119; continue; }
  pc = 0x110a712c; continue;
 }
 0x110a712c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x110a7187; continue;
 }
 0x110a713b => {
  { let v: u32 = 0x1117ae44u32; cpu.edi = v; }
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
  cpu.push(0x110a7158); f_11116d20(cpu);
  { let v: u32 = 0x1117ae44u32; cpu.edi = v; }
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
  pc = 0x110a7187; continue;
 }
 0x110a7187 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1a4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) | 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.eax)), cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a71b5; continue; }
  pc = 0x110a71af; continue;
 }
 0x110a71af => {
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | cpu.edi; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a71b5; continue;
 }
 0x110a71b5 => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x2u8); }
  if !cpu.zf { pc = 0x110a71d3; continue; }
  pc = 0x110a71bb; continue;
 }
 0x110a71bb => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110a71c4); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x2000000u32; cpu.w32(0x218u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a71e4; continue;
 }
 0x110a71d3 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110a71db); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | cpu.edi; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a71e4; continue;
 }
 0x110a71e4 => {
  { let v = 0x1118fd24u32; cpu.push(v); }
  { let v: u32 = 0x1a0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x194u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x110a71fe); f_110022a0(cpu);
  { let v = 0x1118fd24u32; cpu.push(v); }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x110a720e); f_110022a0(cpu);
  { let v = 0x111727bcu32; cpu.push(v); }
  { let v: u32 = 0x1acu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x40400000u32; cpu.w32(0x1b8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xc0400000u32; cpu.w32(0x1bcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x198u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x110a7238); f_110022a0(cpu);
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x110a7278; continue; }
  pc = 0x110a723e; continue;
 }
 0x110a723e => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a7245); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u8 = 0x7u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a7263; continue; }
  pc = 0x110a7255; continue;
 }
 0x110a7255 => {
  { let v = 0x11193d48u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a7261); f_110a01f0(cpu);
  pc = 0x110a7265; continue;
 }
 0x110a7263 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110a7265; continue;
 }
 0x110a7265 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a7278); f_110a26b0(cpu);
  pc = 0x110a7278; continue;
 }
 0x110a7278 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a7290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a7290); }
 let mut pc: u32 = 0x110a7290;
 loop { match pc {
 0x110a7290 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110a7298); f_110a72b0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x110a72a8; continue; }
  pc = 0x110a729f; continue;
 }
 0x110a729f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a72a5); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110a72a8; continue;
 }
 0x110a72a8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a72b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a72b0); }
 let mut pc: u32 = 0x110a72b0;
 loop { match pc {
 0x110a72b0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114caaeu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = 0x5u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a7306; continue; }
  pc = 0x110a72e3; continue;
 }
 0x110a72e3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a7300; continue; }
  pc = 0x110a72ec; continue;
 }
 0x110a72ec => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a7300; continue; }
  pc = 0x110a72f0; continue;
 }
 0x110a72f0 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a72f7); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a72fd); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a7300; continue;
 }
 0x110a7300 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1b4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a7306; continue;
 }
 0x110a7306 => {
  { let v: u32 = cpu.r32(0x1b0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a7338; continue; }
  pc = 0x110a7315; continue;
 }
 0x110a7315 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a7332; continue; }
  pc = 0x110a731e; continue;
 }
 0x110a731e => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a7332; continue; }
  pc = 0x110a7322; continue;
 }
 0x110a7322 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a7329); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a732f); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a7332; continue;
 }
 0x110a7332 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1b0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a7338; continue;
 }
 0x110a7338 => {
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a736a; continue; }
  pc = 0x110a7347; continue;
 }
 0x110a7347 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a7364; continue; }
  pc = 0x110a7350; continue;
 }
 0x110a7350 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a7364; continue; }
  pc = 0x110a7354; continue;
 }
 0x110a7354 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a735b); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a7361); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a7364; continue;
 }
 0x110a7364 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1acu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a736a; continue;
 }
 0x110a736a => {
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a739c; continue; }
  pc = 0x110a7379; continue;
 }
 0x110a7379 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a7396; continue; }
  pc = 0x110a7382; continue;
 }
 0x110a7382 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a7396; continue; }
  pc = 0x110a7386; continue;
 }
 0x110a7386 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a738d); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a7393); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a7396; continue;
 }
 0x110a7396 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1a8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a739c; continue;
 }
 0x110a739c => {
  { let v: u32 = cpu.r32(0x1a0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a73ce; continue; }
  pc = 0x110a73ab; continue;
 }
 0x110a73ab => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a73c8; continue; }
  pc = 0x110a73b4; continue;
 }
 0x110a73b4 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a73c8; continue; }
  pc = 0x110a73b8; continue;
 }
 0x110a73b8 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a73bf); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a73c5); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a73c8; continue;
 }
 0x110a73c8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1a0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a73ce; continue;
 }
 0x110a73ce => {
  { let v: u32 = cpu.r32(0x19cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a73ff; continue; }
  pc = 0x110a73dc; continue;
 }
 0x110a73dc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a73f9; continue; }
  pc = 0x110a73e5; continue;
 }
 0x110a73e5 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a73f9; continue; }
  pc = 0x110a73e9; continue;
 }
 0x110a73e9 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a73f0); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a73f6); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a73f9; continue;
 }
 0x110a73f9 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x19cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a73ff; continue;
 }
 0x110a73ff => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a740e); f_11074d50(cpu);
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
pub fn f_110a7420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a7420); }
 let mut pc: u32 = 0x110a7420;
 loop { match pc {
 0x110a7420 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x198u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a7456; continue; }
  pc = 0x110a742e; continue;
 }
 0x110a742e => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if !cpu.zf { pc = 0x110a7456; continue; }
  pc = 0x110a7434; continue;
 }
 0x110a7434 => {
  { let v = 0x111a9358u32; cpu.push(v); }
  cpu.push(0x110a743e); f_110a2980(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3e800000u32; cpu.push(v); }
  { let v = 0x111a9358u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a7451); f_11012640(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a7456 => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1bcu32.wrapping_add(cpu.ebx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110a74d2; continue; }
  pc = 0x110a7469; continue;
 }
 0x110a7469 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a74a0; continue; }
  pc = 0x110a747a; continue;
 }
 0x110a747a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a74a0; continue; }
  pc = 0x110a7481; continue;
 }
 0x110a7481 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a7494; continue; }
  pc = 0x110a7485; continue;
 }
 0x110a7485 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a7491); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a7494; continue;
 }
 0x110a7494 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a749c); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a74b1; continue;
 }
 0x110a74a0 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a74ac); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110a74b1; continue;
 }
 0x110a74b1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a74b7); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112b6230u32; cpu.push(v); }
  cpu.push(0x110a74c2); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x110a74d2; continue; }
  pc = 0x110a74ca; continue;
 }
 0x110a74ca => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a74d2); f_110d2b70(cpu);
  pc = 0x110a74d2; continue;
 }
 0x110a74d2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a74e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a74e0); }
 let mut pc: u32 = 0x110a74e0;
 loop { match pc {
 0x110a74e0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114cad8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x194u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x110a7813; continue; }
  pc = 0x110a750c; continue;
 }
 0x110a750c => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1bcu32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110a7813; continue; }
  pc = 0x110a7523; continue;
 }
 0x110a7523 => {
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a77b1; continue; }
  pc = 0x110a7531; continue;
 }
 0x110a7531 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x110a77b1; continue; }
  pc = 0x110a753a; continue;
 }
 0x110a753a => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110a7544); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x110a754f); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a7813; continue; }
  pc = 0x110a755a; continue;
 }
 0x110a755a => {
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a756a); f_110fe130(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a77fc; continue; }
  pc = 0x110a7572; continue;
 }
 0x110a7572 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a7583); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a75a2); f_11088a50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110a776a; continue; }
  pc = 0x110a75af; continue;
 }
 0x110a75af => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116ee34u32; cpu.push(v); }
  cpu.push(0x110a75bc); f_11065a40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a776a; continue; }
  pc = 0x110a75c7; continue;
 }
 0x110a75c7 => {
  let t = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.push(0x110a75ca); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a75e4; continue; }
  pc = 0x110a75d4; continue;
 }
 0x110a75d4 => {
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x110a75e4); cpu.call(t);
  pc = 0x110a75e4; continue;
 }
 0x110a75e4 => {
  { let v = 0x111a7d08u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a75f0); f_110a2980(cpu);
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a75fc); f_110a2980(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a7603); f_110a2ac0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xfcu32.wrapping_add(cpu.eax)); cpu.push(0x110a7612); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a763f; continue; }
  pc = 0x110a7634; continue;
 }
 0x110a7634 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a763f; continue; }
  pc = 0x110a7638; continue;
 }
 0x110a7638 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a763f); f_11007780(cpu);
  pc = 0x110a763f; continue;
 }
 0x110a763f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a766d; continue; }
  pc = 0x110a7651; continue;
 }
 0x110a7651 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a766d; continue; }
  pc = 0x110a7662; continue;
 }
 0x110a7662 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a766d; continue; }
  pc = 0x110a7666; continue;
 }
 0x110a7666 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a766d); f_11007780(cpu);
  pc = 0x110a766d; continue;
 }
 0x110a766d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a76a3; continue; }
  pc = 0x110a7675; continue;
 }
 0x110a7675 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a76a3; continue; }
  pc = 0x110a767a; continue;
 }
 0x110a767a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a7698); f_110019e0(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x54u32.wrapping_add(cpu.edx)); cpu.push(0x110a76a1); cpu.call(t);
  pc = 0x110a7705; continue;
 }
 0x110a76a3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xc0u32.wrapping_add(cpu.eax)); cpu.push(0x110a76b2); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11173980u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196b4cu32); cpu.push(0x110a76cd); cpu.call(t);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a7705; continue; }
  pc = 0x110a76dc; continue;
 }
 0x110a76dc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a7701; continue; }
  pc = 0x110a76ed; continue;
 }
 0x110a76ed => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a7701; continue; }
  pc = 0x110a76f1; continue;
 }
 0x110a76f1 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a76f8); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a76fe); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a7701; continue;
 }
 0x110a7701 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a7705; continue;
 }
 0x110a7705 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110a7712; continue; }
  pc = 0x110a7709; continue;
 }
 0x110a7709 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110a7712); cpu.call(t);
  pc = 0x110a7712; continue;
 }
 0x110a7712 => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153100u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.st(0); cpu.wf32(0x1bcu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  if cpu.zf { pc = 0x110a7813; continue; }
  pc = 0x110a7738; continue;
 }
 0x110a7738 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a7813; continue; }
  pc = 0x110a774d; continue;
 }
 0x110a774d => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110a7813; continue; }
  pc = 0x110a7755; continue;
 }
 0x110a7755 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a775c); f_1100a5a0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a7762); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a7813; continue;
 }
 0x110a776a => {
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11173990u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110a777e); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a77ad; continue; }
  pc = 0x110a7791; continue;
 }
 0x110a7791 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a77ad; continue; }
  pc = 0x110a77a2; continue;
 }
 0x110a77a2 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a77ad; continue; }
  pc = 0x110a77a6; continue;
 }
 0x110a77a6 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a77ad); f_11007780(cpu);
  pc = 0x110a77ad; continue;
 }
 0x110a77ad => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x110a7815; continue;
 }
 0x110a77b1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a77b8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a8908u32; cpu.push(v); }
  cpu.push(0x110a77c3); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a77ce; continue; }
  pc = 0x110a77ca; continue;
 }
 0x110a77ca => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x110a7815; continue;
 }
 0x110a77ce => {
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a77dd); f_11089fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110a7800; continue; }
  pc = 0x110a77e4; continue;
 }
 0x110a77e4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a77ea); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a8938u32; cpu.push(v); }
  cpu.push(0x110a77f5); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a7800; continue; }
  pc = 0x110a77fc; continue;
 }
 0x110a77fc => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x110a7815; continue;
 }
 0x110a7800 => {
  { let v = 0x1117ab08u32; cpu.push(v); }
  { let v = 0x1117ae2cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110a7810); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a7813; continue;
 }
 0x110a7813 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x110a7815; continue;
 }
 0x110a7815 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a7830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a7830); }
 let mut pc: u32 = 0x110a7830;
 loop { match pc {
 0x110a7830 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114cb00u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110a7869; continue; }
  pc = 0x110a7855; continue;
 }
 0x110a7855 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(32);  return;
 }
 0x110a7869 => {
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x110a787b); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110a79e0; continue; }
  pc = 0x110a7888; continue;
 }
 0x110a7888 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a788e); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a8938u32; cpu.push(v); }
  cpu.push(0x110a7899); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a79e0; continue; }
  pc = 0x110a78a4; continue;
 }
 0x110a78a4 => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a7915); f_110a8c40(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x110a7934); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a7964; continue; }
  pc = 0x110a7948; continue;
 }
 0x110a7948 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a7964; continue; }
  pc = 0x110a7959; continue;
 }
 0x110a7959 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a7964; continue; }
  pc = 0x110a795d; continue;
 }
 0x110a795d => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a7964); f_11007780(cpu);
  pc = 0x110a7964; continue;
 }
 0x110a7964 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a796b); f_110a8d00(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a797d); f_110a8c70(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x110a799c); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  if cpu.zf { pc = 0x110a79bb; continue; }
  pc = 0x110a79ae; continue;
 }
 0x110a79ae => {
  cpu.push(0x110a79b3); f_11006d80(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110a79bb; continue;
 }
 0x110a79bb => {
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  cpu.push(0x110a79d3); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a7ac3; continue;
 }
 0x110a79e0 => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1b0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  cpu.push(0x110a7a60); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x1b0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  cpu.push(0x110a7a8c); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x110a7abb; continue; }
  pc = 0x110a7ab0; continue;
 }
 0x110a7ab0 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a7abb; continue; }
  pc = 0x110a7ab4; continue;
 }
 0x110a7ab4 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a7abb); f_11007780(cpu);
  pc = 0x110a7abb; continue;
 }
 0x110a7abb => {
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a7ac3; continue;
 }
 0x110a7ac3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x198u32.wrapping_add(cpu.esi), v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a7ad4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a8908u32; cpu.push(v); }
  cpu.push(0x110a7adf); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a7b20; continue; }
  pc = 0x110a7ae6; continue;
 }
 0x110a7ae6 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a7ae8; continue;
 }
 0x110a7ae8 => {
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a7af7); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110a7b20; continue; }
  pc = 0x110a7b00; continue;
 }
 0x110a7b00 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a7b06); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a9248u32; cpu.push(v); }
  cpu.push(0x110a7b11); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a7ae8; continue; }
  pc = 0x110a7b18; continue;
 }
 0x110a7b18 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x198u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a7ae8; continue;
 }
 0x110a7b20 => {
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110a7b33; continue; }
  pc = 0x110a7b2c; continue;
 }
 0x110a7b2c => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x194u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a7b33; continue;
 }
 0x110a7b33 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(32);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a7b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a7b50); }
 let mut pc: u32 = 0x110a7b50;
 loop { match pc {
 0x110a7b50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114cb36u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1a0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110a7cd7; continue; }
  pc = 0x110a7b82; continue;
 }
 0x110a7b82 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebp); }
  if cpu.zf { pc = 0x110a7cd7; continue; }
  pc = 0x110a7b8b; continue;
 }
 0x110a7b8b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110a7b94); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if cpu.zf { pc = 0x110a7cd7; continue; }
  pc = 0x110a7ba1; continue;
 }
 0x110a7ba1 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110a7ba8); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a7bc7; continue; }
  pc = 0x110a7bb7; continue;
 }
 0x110a7bb7 => {
  { let v = 0x11193a20u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a7bc3); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110a7bc9; continue;
 }
 0x110a7bc7 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110a7bc9; continue;
 }
 0x110a7bc9 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x110a7c15; continue; }
  pc = 0x110a7bd8; continue;
 }
 0x110a7bd8 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110a7bdf); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = 0x1u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a7c01; continue; }
  pc = 0x110a7bf4; continue;
 }
 0x110a7bf4 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a7bfd); f_11028fc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x110a7c03; continue;
 }
 0x110a7c01 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110a7c03; continue;
 }
 0x110a7c03 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110a7c15); f_11028600(cpu);
  pc = 0x110a7c15; continue;
 }
 0x110a7c15 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110a7c23); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110a7c3b; continue; }
  pc = 0x110a7c32; continue;
 }
 0x110a7c32 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a7c3b); f_11028600(cpu);
  pc = 0x110a7c3b; continue;
 }
 0x110a7c3b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110a7c50; continue; }
  pc = 0x110a7c45; continue;
 }
 0x110a7c45 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a7c50); f_11028600(cpu);
  pc = 0x110a7c50; continue;
 }
 0x110a7c50 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110a7c65); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110a7c98; continue; }
  pc = 0x110a7c78; continue;
 }
 0x110a7c78 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebp); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110a7c94; continue; }
  pc = 0x110a7c89; continue;
 }
 0x110a7c89 => {
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110a7c94; continue; }
  pc = 0x110a7c8d; continue;
 }
 0x110a7c8d => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a7c94); f_11007780(cpu);
  pc = 0x110a7c94; continue;
 }
 0x110a7c94 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x110a7c98; continue;
 }
 0x110a7c98 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a7ca9); f_11065c90(cpu);
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a7cb3); f_110a26b0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1a0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a7cc6); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if !cpu.zf { pc = 0x110a7ba1; continue; }
  pc = 0x110a7cd3; continue;
 }
 0x110a7cd3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x110a7cd7; continue;
 }
 0x110a7cd7 => {
  { let v: u32 = cpu.r32(0x19cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110a7d1a; continue; }
  pc = 0x110a7ce7; continue;
 }
 0x110a7ce7 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebp); }
  if cpu.zf { pc = 0x110a7d1a; continue; }
  pc = 0x110a7cec; continue;
 }
 0x110a7cec => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110a7cfb); f_110019e0(cpu);
  cpu.push(0x110a7d00); f_1108a840(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x110a7d1a; continue; }
  pc = 0x110a7d07; continue;
 }
 0x110a7d07 => {
  { let v = 0x11173c84u32; cpu.push(v); }
  { let v = 0x1117ae50u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a7d17); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110a7d1a; continue;
 }
 0x110a7d1a => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x38u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a7d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a7d30); }
 let mut pc: u32 = 0x110a7d30;
 loop { match pc {
 0x110a7d30 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1a0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a7d97; continue; }
  pc = 0x110a7d3e; continue;
 }
 0x110a7d3e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110a7d97; continue; }
  pc = 0x110a7d45; continue;
 }
 0x110a7d45 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x110a7d4f); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a7d97; continue; }
  pc = 0x110a7d58; continue;
 }
 0x110a7d58 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a7d5e); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11193270u32; cpu.push(v); }
  cpu.push(0x110a7d69); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a7d7f; continue; }
  pc = 0x110a7d70; continue;
 }
 0x110a7d70 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a7d77); f_1106cc10(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a7e1b; continue; }
  pc = 0x110a7d7f; continue;
 }
 0x110a7d7f => {
  { let v: u32 = cpu.r32(0x1a0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a7d8e); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110a7d58; continue; }
  pc = 0x110a7d97; continue;
 }
 0x110a7d97 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x198u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1b8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x1bcu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a7db9); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a8908u32; cpu.push(v); }
  cpu.push(0x110a7dc4); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a7e3a; continue; }
  pc = 0x110a7dcb; continue;
 }
 0x110a7dcb => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110a7dcd; continue;
 }
 0x110a7dcd => {
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a7ddc); f_11089fd0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a7e3a; continue; }
  pc = 0x110a7de5; continue;
 }
 0x110a7de5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110a7deb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a9248u32; cpu.push(v); }
  cpu.push(0x110a7df6); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a7dcd; continue; }
  pc = 0x110a7dfd; continue;
 }
 0x110a7dfd => {
  { let v: u32 = 0x0u32; cpu.w32(0x198u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1b8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1bcu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x110a7dcd; continue;
 }
 0x110a7e1b => {
  { let v = 0x111a9358u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a7e27); f_110a2980(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3e800000u32; cpu.push(v); }
  { let v = 0x111a9358u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a7e3a); f_11012640(cpu);
  pc = 0x110a7e3a; continue;
 }
 0x110a7e3a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a7e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a7e40); }
 let mut pc: u32 = 0x110a7e40;
 loop { match pc {
 0x110a7e40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a7e7c; continue; }
  pc = 0x110a7e56; continue;
 }
 0x110a7e56 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110a7e7c; continue; }
  pc = 0x110a7e5d; continue;
 }
 0x110a7e5d => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110a7e70; continue; }
  pc = 0x110a7e61; continue;
 }
 0x110a7e61 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a7e6d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a7e70; continue;
 }
 0x110a7e70 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a7e78); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a7e90; continue;
 }
 0x110a7e7c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a7e88); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110a7e90; continue;
 }
 0x110a7e90 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x19cu32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110a7eb6; continue; }
  pc = 0x110a7e9a; continue;
 }
 0x110a7e9a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a7ea3); f_11116d20(cpu);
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
 0x110a7eb6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a7f11; continue; }
  pc = 0x110a7ebc; continue;
 }
 0x110a7ebc => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110a7f51; continue; }
  pc = 0x110a7ec4; continue;
 }
 0x110a7ec4 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a7ecb); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110a7f11; continue; }
  pc = 0x110a7ed3; continue;
 }
 0x110a7ed3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110a7f11; continue; }
  pc = 0x110a7edc; continue;
 }
 0x110a7edc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110a7ef8; continue; }
  pc = 0x110a7ee8; continue;
 }
 0x110a7ee8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a7ee8; continue; }
  pc = 0x110a7ef8; continue;
 }
 0x110a7ef8 => {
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
 0x110a7f11 => {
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
  cpu.push(0x110a7f2b); f_11116d20(cpu);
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
  pc = 0x110a7f51; continue;
 }
 0x110a7f51 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a7f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a7f60); }
 let mut pc: u32 = 0x110a7f60;
 loop { match pc {
 0x110a7f60 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a7f9c; continue; }
  pc = 0x110a7f76; continue;
 }
 0x110a7f76 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110a7f9c; continue; }
  pc = 0x110a7f7d; continue;
 }
 0x110a7f7d => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110a7f90; continue; }
  pc = 0x110a7f81; continue;
 }
 0x110a7f81 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a7f8d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a7f90; continue;
 }
 0x110a7f90 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a7f98); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a7fb0; continue;
 }
 0x110a7f9c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a7fa8); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110a7fb0; continue;
 }
 0x110a7fb0 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x1a0u32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110a7fd6; continue; }
  pc = 0x110a7fba; continue;
 }
 0x110a7fba => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a7fc3); f_11116d20(cpu);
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
 0x110a7fd6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a8031; continue; }
  pc = 0x110a7fdc; continue;
 }
 0x110a7fdc => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110a8071; continue; }
  pc = 0x110a7fe4; continue;
 }
 0x110a7fe4 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a7feb); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110a8031; continue; }
  pc = 0x110a7ff3; continue;
 }
 0x110a7ff3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110a8031; continue; }
  pc = 0x110a7ffc; continue;
 }
 0x110a7ffc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110a8018; continue; }
  pc = 0x110a8008; continue;
 }
 0x110a8008 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a8008; continue; }
  pc = 0x110a8018; continue;
 }
 0x110a8018 => {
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
 0x110a8031 => {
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
  cpu.push(0x110a804b); f_11116d20(cpu);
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
  pc = 0x110a8071; continue;
 }
 0x110a8071 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8080); }
 let mut pc: u32 = 0x110a8080;
 loop { match pc {
 0x110a8080 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a80bc; continue; }
  pc = 0x110a8096; continue;
 }
 0x110a8096 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110a80bc; continue; }
  pc = 0x110a809d; continue;
 }
 0x110a809d => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110a80b0; continue; }
  pc = 0x110a80a1; continue;
 }
 0x110a80a1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a80ad); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a80b0; continue;
 }
 0x110a80b0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a80b8); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a80d0; continue;
 }
 0x110a80bc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a80c8); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110a80d0; continue;
 }
 0x110a80d0 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x1b0u32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110a80f6; continue; }
  pc = 0x110a80da; continue;
 }
 0x110a80da => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a80e3); f_11116d20(cpu);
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
 0x110a80f6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a8151; continue; }
  pc = 0x110a80fc; continue;
 }
 0x110a80fc => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110a8191; continue; }
  pc = 0x110a8104; continue;
 }
 0x110a8104 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a810b); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110a8151; continue; }
  pc = 0x110a8113; continue;
 }
 0x110a8113 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110a8151; continue; }
  pc = 0x110a811c; continue;
 }
 0x110a811c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110a8138; continue; }
  pc = 0x110a8128; continue;
 }
 0x110a8128 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a8128; continue; }
  pc = 0x110a8138; continue;
 }
 0x110a8138 => {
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
 0x110a8151 => {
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
  cpu.push(0x110a816b); f_11116d20(cpu);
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
  pc = 0x110a8191; continue;
 }
 0x110a8191 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a81a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a81a0); }
 let mut pc: u32 = 0x110a81a0;
 loop { match pc {
 0x110a81a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a81dc; continue; }
  pc = 0x110a81b6; continue;
 }
 0x110a81b6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110a81dc; continue; }
  pc = 0x110a81bd; continue;
 }
 0x110a81bd => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110a81d0; continue; }
  pc = 0x110a81c1; continue;
 }
 0x110a81c1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a81cd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a81d0; continue;
 }
 0x110a81d0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a81d8); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a81f0; continue;
 }
 0x110a81dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a81e8); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110a81f0; continue;
 }
 0x110a81f0 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x1a8u32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110a8216; continue; }
  pc = 0x110a81fa; continue;
 }
 0x110a81fa => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a8203); f_11116d20(cpu);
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
 0x110a8216 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a8271; continue; }
  pc = 0x110a821c; continue;
 }
 0x110a821c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110a82b1; continue; }
  pc = 0x110a8224; continue;
 }
 0x110a8224 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a822b); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110a8271; continue; }
  pc = 0x110a8233; continue;
 }
 0x110a8233 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110a8271; continue; }
  pc = 0x110a823c; continue;
 }
 0x110a823c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110a8258; continue; }
  pc = 0x110a8248; continue;
 }
 0x110a8248 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a8248; continue; }
  pc = 0x110a8258; continue;
 }
 0x110a8258 => {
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
 0x110a8271 => {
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
  cpu.push(0x110a828b); f_11116d20(cpu);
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
  pc = 0x110a82b1; continue;
 }
 0x110a82b1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a82c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a82c0); }
 let mut pc: u32 = 0x110a82c0;
 loop { match pc {
 0x110a82c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a82fc; continue; }
  pc = 0x110a82d6; continue;
 }
 0x110a82d6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110a82fc; continue; }
  pc = 0x110a82dd; continue;
 }
 0x110a82dd => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110a82f0; continue; }
  pc = 0x110a82e1; continue;
 }
 0x110a82e1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a82ed); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a82f0; continue;
 }
 0x110a82f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a82f8); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a8310; continue;
 }
 0x110a82fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a8308); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110a8310; continue;
 }
 0x110a8310 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x1b4u32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110a8336; continue; }
  pc = 0x110a831a; continue;
 }
 0x110a831a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a8323); f_11116d20(cpu);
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
 0x110a8336 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a8391; continue; }
  pc = 0x110a833c; continue;
 }
 0x110a833c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110a83d1; continue; }
  pc = 0x110a8344; continue;
 }
 0x110a8344 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a834b); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110a8391; continue; }
  pc = 0x110a8353; continue;
 }
 0x110a8353 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110a8391; continue; }
  pc = 0x110a835c; continue;
 }
 0x110a835c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110a8378; continue; }
  pc = 0x110a8368; continue;
 }
 0x110a8368 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a8368; continue; }
  pc = 0x110a8378; continue;
 }
 0x110a8378 => {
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
 0x110a8391 => {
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
  cpu.push(0x110a83ab); f_11116d20(cpu);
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
  pc = 0x110a83d1; continue;
 }
 0x110a83d1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a83e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a83e0); }
 let mut pc: u32 = 0x110a83e0;
 loop { match pc {
 0x110a83e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110a8423; continue; }
  pc = 0x110a83f5; continue;
 }
 0x110a83f5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110a8423; continue; }
  pc = 0x110a83fc; continue;
 }
 0x110a83fc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110a840f; continue; }
  pc = 0x110a8400; continue;
 }
 0x110a8400 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a840c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110a840f; continue;
 }
 0x110a840f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a8417); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1a4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110a8423 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110a842f); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1a4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8440); }
 let mut pc: u32 = 0x110a8440;
 loop { match pc {
 0x110a8440 => {
  cpu.push(0x110a8445); f_110a8450(cpu);
  pc = 0x110a8480; continue;
 }
 0x110a8480 => {
  { let v = 0x110a8490u32; cpu.push(v); }
  cpu.push(0x110a848a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8450); }
 let mut pc: u32 = 0x110a8450;
 loop { match pc {
 0x110a8450 => {
  { let v = 0x1c0u32; cpu.push(v); }
  { let v = 0x110a84b0u32; cpu.push(v); }
  { let v = 0x111a9dc8u32; cpu.push(v); }
  { let v = 0x1117ae2cu32; cpu.push(v); }
  { let v = 0x1117ae6cu32; cpu.push(v); }
  { let v = 0x1117ae60u32; cpu.push(v); }
  { let v: u32 = 0x111a8908u32; cpu.ecx = v; }
  cpu.push(0x110a8478); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8490); }
 let mut pc: u32 = 0x110a8490;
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
 0x110a8490 => {
  { let v: u8 = cpu.r8(0x111a8abfu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a84ae; continue; }
  pc = 0x110a849c; continue;
 }
 0x110a849c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8abfu32, v); }
  { let v: u32 = 0x111a8908u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a84ae => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a84b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a84b0); }
 let mut pc: u32 = 0x110a84b0;
 loop { match pc {
 0x110a84b0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114cb4bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1c0u32; cpu.push(v); }
  cpu.push(0x110a84d0); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a84f9; continue; }
  pc = 0x110a84e3; continue;
 }
 0x110a84e3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a84ea); f_110a8520(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a84f9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8510); }
 let mut pc: u32 = 0x110a8510;
 loop { match pc {
 0x110a8510 => {
  { let v: u32 = 0x111a8908u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8520); }
 let mut pc: u32 = 0x110a8520;
 loop { match pc {
 0x110a8520 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114cb68u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a8544); f_110a6fb0(cpu);
  { let v: u32 = 0x1115598cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a8617; continue; }
  pc = 0x110a855d; continue;
 }
 0x110a855d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx | 0x2u32; cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x110a85b3; continue; }
  pc = 0x110a856c; continue;
 }
 0x110a856c => {
  { let v: u32 = 0x1117ae88u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  if cpu.zf { pc = 0x110a859b; continue; }
  pc = 0x110a857e; continue;
 }
 0x110a857e => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = 0x1117ae88u32; cpu.push(v); }
  cpu.push(0x110a8596); f_11139d8d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x110a85a3; continue;
 }
 0x110a859b => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a85a3; continue;
 }
 0x110a85a3 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = 0x11170a10u32; cpu.push(v); }
  pc = 0x110a85f8; continue;
 }
 0x110a85b3 => {
  { let v: u32 = 0x1117ae7cu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  if cpu.zf { pc = 0x110a85e2; continue; }
  pc = 0x110a85c5; continue;
 }
 0x110a85c5 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = 0x1117ae7cu32; cpu.push(v); }
  cpu.push(0x110a85dd); f_11139d8d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x110a85ea; continue;
 }
 0x110a85e2 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a85ea; continue;
 }
 0x110a85ea => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = 0x1116df44u32; cpu.push(v); }
  pc = 0x110a85f8; continue;
 }
 0x110a85f8 => {
  cpu.push(0x110a85fd); f_11006db0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a8604); f_110769f0(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110a860d); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | 0x1u32; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a8617; continue;
 }
 0x110a8617 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8630); }
 let mut pc: u32 = 0x110a8630;
 loop { match pc {
 0x110a8630 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110a8638); f_110a8650(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x110a8648; continue; }
  pc = 0x110a863f; continue;
 }
 0x110a863f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a8645); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110a8648; continue;
 }
 0x110a8648 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8650); }
 let mut pc: u32 = 0x110a8650;
 loop { match pc {
 0x110a8650 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114cbceu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = 0x5u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a86a6; continue; }
  pc = 0x110a8683; continue;
 }
 0x110a8683 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a86a0; continue; }
  pc = 0x110a868c; continue;
 }
 0x110a868c => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a86a0; continue; }
  pc = 0x110a8690; continue;
 }
 0x110a8690 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a8697); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a869d); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a86a0; continue;
 }
 0x110a86a0 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1b4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a86a6; continue;
 }
 0x110a86a6 => {
  { let v: u32 = cpu.r32(0x1b0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a86d8; continue; }
  pc = 0x110a86b5; continue;
 }
 0x110a86b5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a86d2; continue; }
  pc = 0x110a86be; continue;
 }
 0x110a86be => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a86d2; continue; }
  pc = 0x110a86c2; continue;
 }
 0x110a86c2 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a86c9); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a86cf); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a86d2; continue;
 }
 0x110a86d2 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1b0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a86d8; continue;
 }
 0x110a86d8 => {
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a870a; continue; }
  pc = 0x110a86e7; continue;
 }
 0x110a86e7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110a8704; continue; }
  pc = 0x110a86f0; continue;
 }
 0x110a86f0 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110a8704; continue; }
  pc = 0x110a86f4; continue;
 }
 0x110a86f4 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110a86fb); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a8701); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a8704; continue;
 }
 0x110a8704 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1acu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a870a; continue;
 }
 0x110a870a => {
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a8733; continue; }
  pc = 0x110a8719; continue;
 }
 0x110a8719 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x110a872d; continue; }
  pc = 0x110a8722; continue;
 }
 0x110a8722 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a872d; continue; }
  pc = 0x110a8726; continue;
 }
 0x110a8726 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a872d); f_11007780(cpu);
  pc = 0x110a872d; continue;
 }
 0x110a872d => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1a8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a8733; continue;
 }
 0x110a8733 => {
  { let v: u32 = cpu.r32(0x1a0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a875c; continue; }
  pc = 0x110a8742; continue;
 }
 0x110a8742 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x110a8756; continue; }
  pc = 0x110a874b; continue;
 }
 0x110a874b => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a8756; continue; }
  pc = 0x110a874f; continue;
 }
 0x110a874f => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a8756); f_11007780(cpu);
  pc = 0x110a8756; continue;
 }
 0x110a8756 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1a0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110a875c; continue;
 }
 0x110a875c => {
  { let v: u32 = cpu.r32(0x19cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a8784; continue; }
  pc = 0x110a876a; continue;
 }
 0x110a876a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x110a877e; continue; }
  pc = 0x110a8773; continue;
 }
 0x110a8773 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110a877e; continue; }
  pc = 0x110a8777; continue;
 }
 0x110a8777 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110a877e); f_11007780(cpu);
  pc = 0x110a877e; continue;
 }
 0x110a877e => {
  { let v: u32 = cpu.ebx; cpu.w32(0x19cu32.wrapping_add(cpu.esi), v); }
  pc = 0x110a8784; continue;
 }
 0x110a8784 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a8793); f_11074d50(cpu);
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
pub fn f_110a87b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a87b0); }
 let mut pc: u32 = 0x110a87b0;
 loop { match pc {
 0x110a87b0 => {
  cpu.push(0x110a87b5); f_110a87c0(cpu);
  pc = 0x110a87f0; continue;
 }
 0x110a87f0 => {
  { let v = 0x110a8800u32; cpu.push(v); }
  cpu.push(0x110a87fa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a87c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a87c0); }
 let mut pc: u32 = 0x110a87c0;
 loop { match pc {
 0x110a87c0 => {
  { let v = 0x1a0u32; cpu.push(v); }
  { let v = 0x110a8820u32; cpu.push(v); }
  { let v = 0x1117a5f0u32; cpu.push(v); }
  { let v = 0x1116f1f4u32; cpu.push(v); }
  { let v = 0x1117aea8u32; cpu.push(v); }
  { let v = 0x1117ae94u32; cpu.push(v); }
  { let v: u32 = 0x111a8938u32; cpu.ecx = v; }
  cpu.push(0x110a87e8); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8800); }
 let mut pc: u32 = 0x110a8800;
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
 0x110a8800 => {
  { let v: u8 = cpu.r8(0x111a8abau32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a881e; continue; }
  pc = 0x110a880c; continue;
 }
 0x110a880c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111a8abau32, v); }
  { let v: u32 = 0x111a8938u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110a881e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8820); }
 let mut pc: u32 = 0x110a8820;
 loop { match pc {
 0x110a8820 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114cbebu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1a0u32; cpu.push(v); }
  cpu.push(0x110a8840); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110a8869; continue; }
  pc = 0x110a8853; continue;
 }
 0x110a8853 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110a885a); f_110a8890(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110a8869 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8880); }
 let mut pc: u32 = 0x110a8880;
 loop { match pc {
 0x110a8880 => {
  { let v: u32 = 0x111a8938u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8890); }
 let mut pc: u32 = 0x110a8890;
 loop { match pc {
 0x110a8890 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114cc24u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a88b7); f_11074900(cpu);
  { let v: u32 = 0x198u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110a88d0); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x19cu32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x110a88f0); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x11155a00u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = 0x2u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110a8a24; continue; }
  pc = 0x110a8910; continue;
 }
 0x110a8910 => {
  { let v: u32 = 0x1117ae44u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110a8936; continue; }
  pc = 0x110a8919; continue;
 }
 0x110a8919 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110a8923); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a89ed; continue;
 }
 0x110a8936 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110a89a1; continue; }
  pc = 0x110a893d; continue;
 }
 0x110a893d => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1117ae44u32); }
  if cpu.zf { pc = 0x110a89ed; continue; }
  pc = 0x110a8949; continue;
 }
 0x110a8949 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110a8950); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1117ae44u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110a89a1; continue; }
  pc = 0x110a895c; continue;
 }
 0x110a895c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x1117ae44u32); }
  if cpu.cf { pc = 0x110a89a1; continue; }
  pc = 0x110a8969; continue;
 }
 0x110a8969 => {
  { let v: u8 = cpu.r8(0x1117ae44u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1117ae44u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110a8990; continue; }
  pc = 0x110a897c; continue;
 }
 0x110a897c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1117ae44u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a897c; continue; }
  pc = 0x110a8990; continue;
 }
 0x110a8990 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110a89ed; continue;
 }
 0x110a89a1 => {
  { let v: u32 = 0x1117ae44u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110a89be); f_11116d20(cpu);
  { let v: u32 = 0x1117ae44u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110a89ed; continue;
 }
 0x110a89ed => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x194u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110a8a01); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) | 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.eax)), cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110a8a24; continue; }
  pc = 0x110a8a1e; continue;
 }
 0x110a8a1e => {
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | cpu.esi; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110a8a24; continue;
 }
 0x110a8a24 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8a40); }
 let mut pc: u32 = 0x110a8a40;
 loop { match pc {
 0x110a8a40 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110a8a48); f_110a8a60(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x110a8a58; continue; }
  pc = 0x110a8a4f; continue;
 }
 0x110a8a4f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a8a55); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110a8a58; continue;
 }
 0x110a8a58 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8a60); }
 let mut pc: u32 = 0x110a8a60;
 loop { match pc {
 0x110a8a60 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114cc46u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x19cu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a8abf; continue; }
  pc = 0x110a8a90; continue;
 }
 0x110a8a90 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x110a8ab5; continue; }
  pc = 0x110a8a99; continue;
 }
 0x110a8a99 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a8ab5; continue; }
  pc = 0x110a8a9d; continue;
 }
 0x110a8a9d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a8aac; continue; }
  pc = 0x110a8aa3; continue;
 }
 0x110a8aa3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a8aa9); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a8aac; continue;
 }
 0x110a8aac => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a8ab2); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a8ab5; continue;
 }
 0x110a8ab5 => {
  { let v: u32 = 0x0u32; cpu.w32(0x19cu32.wrapping_add(cpu.edi), v); }
  pc = 0x110a8abf; continue;
 }
 0x110a8abf => {
  { let v: u32 = cpu.r32(0x198u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a8afd; continue; }
  pc = 0x110a8ace; continue;
 }
 0x110a8ace => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x110a8af3; continue; }
  pc = 0x110a8ad7; continue;
 }
 0x110a8ad7 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a8af3; continue; }
  pc = 0x110a8adb; continue;
 }
 0x110a8adb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a8aea; continue; }
  pc = 0x110a8ae1; continue;
 }
 0x110a8ae1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110a8ae7); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a8aea; continue;
 }
 0x110a8aea => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110a8af0); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110a8af3; continue;
 }
 0x110a8af3 => {
  { let v: u32 = 0x0u32; cpu.w32(0x198u32.wrapping_add(cpu.edi), v); }
  pc = 0x110a8afd; continue;
 }
 0x110a8afd => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110a8b0c); f_11074d50(cpu);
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
pub fn f_110a8b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8b20); }
 let mut pc: u32 = 0x110a8b20;
 loop { match pc {
 0x110a8b20 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110a8b5c; continue; }
  pc = 0x110a8b36; continue;
 }
 0x110a8b36 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110a8b5c; continue; }
  pc = 0x110a8b3d; continue;
 }
 0x110a8b3d => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110a8b50; continue; }
  pc = 0x110a8b41; continue;
 }
 0x110a8b41 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110a8b4d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110a8b50; continue;
 }
 0x110a8b50 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a8b58); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110a8b70; continue;
 }
 0x110a8b5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110a8b68); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110a8b70; continue;
 }
 0x110a8b70 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x198u32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110a8b96; continue; }
  pc = 0x110a8b7a; continue;
 }
 0x110a8b7a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a8b83); f_11116d20(cpu);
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
 0x110a8b96 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110a8bf1; continue; }
  pc = 0x110a8b9c; continue;
 }
 0x110a8b9c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110a8c31; continue; }
  pc = 0x110a8ba4; continue;
 }
 0x110a8ba4 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110a8bab); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110a8bf1; continue; }
  pc = 0x110a8bb3; continue;
 }
 0x110a8bb3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110a8bf1; continue; }
  pc = 0x110a8bbc; continue;
 }
 0x110a8bbc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110a8bd8; continue; }
  pc = 0x110a8bc8; continue;
 }
 0x110a8bc8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110a8bc8; continue; }
  pc = 0x110a8bd8; continue;
 }
 0x110a8bd8 => {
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
 0x110a8bf1 => {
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
  cpu.push(0x110a8c0b); f_11116d20(cpu);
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
  pc = 0x110a8c31; continue;
 }
 0x110a8c31 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8c40); }
 let mut pc: u32 = 0x110a8c40;
 loop { match pc {
 0x110a8c40 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x19cu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.ecx))); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110a8c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110a8c70); }
 let mut pc: u32 = 0x110a8c70;
 loop { match pc {
 0x110a8c70 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x198u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.ecx))); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
