#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_00408860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x408860); }
 let mut pc: u32 = 0x408860;
 loop { match pc {
 0x408860 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  if cpu.zf { pc = 0x40889d; continue; }
  pc = 0x408869; continue;
 }
 0x408869 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x408886; continue; }
  pc = 0x40886c; continue;
 }
 0x40886c => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x4088af; continue; }
  pc = 0x40886f; continue;
 }
 0x40886f => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x408880); f_0043ed80(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x408886 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x408897); f_0043ed80(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x40889d => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4088ae); f_0043ed80(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x4088af; continue;
 }
 0x4088af => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004088c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4088c0); }
 let mut pc: u32 = 0x4088c0;
 loop { match pc {
 0x4088c0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4089de; continue; }
  pc = 0x4088d7; continue;
 }
 0x4088d7 => {
  { let v = (cpu.r32(0x9b2174u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x9b2178u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40890a); f_0049e700(cpu);
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  cpu.push(0x408920); f_0049ee00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x4089de; continue; }
  pc = 0x408943; continue;
 }
 0x408943 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40894c; continue; }
  pc = 0x408947; continue;
 }
 0x408947 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x28u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40895b; continue; }
  pc = 0x40894c; continue;
 }
 0x40894c => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x408958); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40895b; continue;
 }
 0x40895b => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x174u32.wrapping_add(cpu.ebp))); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x408997; continue; }
  pc = 0x408989; continue;
 }
 0x408989 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x408992; continue; }
  pc = 0x40898d; continue;
 }
 0x40898d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x40899a; continue;
 }
 0x408992 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x40899a; continue;
 }
 0x408997 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x40899a; continue;
 }
 0x40899a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4089ce; continue; }
  pc = 0x40899e; continue;
 }
 0x40899e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.edx)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x9b21acu32); cpu.push(0x4089cb); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x4089ce; continue;
 }
 0x4089ce => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x28u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408943; continue; }
  pc = 0x4089de; continue;
 }
 0x4089de => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004089f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4089f0); }
 let mut pc: u32 = 0x4089f0;
 loop { match pc {
 0x4089f0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x408a0a); f_004a00d0(cpu);
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x4u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x408a2f); f_004c22df(cpu);
  { let v = cpu.st(0) + cpu.rf64(0x4d5390u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.push(0x408a3d); f_004c22b8(cpu);
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x408ab6; continue; }
  pc = 0x408a4c; continue;
 }
 0x408a4c => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408a5a; continue; }
  pc = 0x408a56; continue;
 }
 0x408a56 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408a69; continue; }
  pc = 0x408a5a; continue;
 }
 0x408a5a => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x408a66); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x408a69; continue;
 }
 0x408a69 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x408a7a); f_00408ac0(cpu);
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x408ab6; continue; }
  pc = 0x408a84; continue;
 }
 0x408a84 => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if !cpu.zf { pc = 0x408ab6; continue; }
  pc = 0x408a8e; continue;
 }
 0x408a8e => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.edi)), 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x408aa3; continue; }
  pc = 0x408a94; continue;
 }
 0x408a94 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x408aa0); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x408aa3; continue;
 }
 0x408aa3 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x408ab6); f_0040a2d0(cpu);
  pc = 0x408ab6; continue;
 }
 0x408ab6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00408ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x408ac0); }
 let mut pc: u32 = 0x408ac0;
 loop { match pc {
 0x408ac0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0e56u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x500ab8u32; cpu.push(v); }
  cpu.push(0x408ae6); f_004379a0(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x408aed); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x408b0c; continue; }
  pc = 0x408afe; continue;
 }
 0x408afe => {
  { let v = 0x500ab8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x408b0a); f_00435a20(cpu);
  pc = 0x408b0e; continue;
 }
 0x408b0c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x408b0e; continue;
 }
 0x408b0e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v = 0x40a00000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x408b23); f_004376d0(cpu);
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x408beb; continue; }
  pc = 0x408b35; continue;
 }
 0x408b35 => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x408b4a; continue; }
  pc = 0x408b39; continue;
 }
 0x408b39 => {
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x408b4a; continue; }
  pc = 0x408b43; continue;
 }
 0x408b43 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x408b4a); cpu.call(t);
  pc = 0x408b4a; continue;
 }
 0x408b4a => {
  { cpu.sub32(cpu.edi, cpu.ebp); }
  { let v: u32 = cpu.edi; cpu.w32(0x174u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x408bda; continue; }
  pc = 0x408b58; continue;
 }
 0x408b58 => {
  { let v = 0x214u32; cpu.push(v); }
  cpu.push(0x408b62); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x408b7f; continue; }
  pc = 0x408b76; continue;
 }
 0x408b76 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x408b7d); f_00409730(cpu);
  pc = 0x408b81; continue;
 }
 0x408b7f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x408b81; continue;
 }
 0x408b81 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x164u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x408b91); f_0040a610(cpu);
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x160u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), cpu.ebp); }
  if !cpu.zf { pc = 0x408bb8; continue; }
  pc = 0x408bae; continue;
 }
 0x408bae => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x408bcb; continue;
 }
 0x408bb8 => {
  { cpu.sub32(cpu.r32(0x500bf4u32), cpu.edi); }
  if !cpu.zf { pc = 0x408bda; continue; }
  pc = 0x408bc0; continue;
 }
 0x408bc0 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x408bcb; continue;
 }
 0x408bcb => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x408bda); f_00409850(cpu);
  pc = 0x408bda; continue;
 }
 0x408bda => {
  { cpu.sub32(cpu.r32(0x174u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x408beb; continue; }
  pc = 0x408be2; continue;
 }
 0x408be2 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x408beb); f_00408860(cpu);
  pc = 0x408beb; continue;
 }
 0x408beb => {
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.esp)), cpu.ebp); }
  if cpu.zf { pc = 0x408c8a; continue; }
  pc = 0x408bf5; continue;
 }
 0x408bf5 => {
  { cpu.sub32(cpu.r32(0x170u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x408c8a; continue; }
  pc = 0x408c01; continue;
 }
 0x408c01 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.edi)), cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x408c49; continue; }
  pc = 0x408c11; continue;
 }
 0x408c11 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408c1a; continue; }
  pc = 0x408c15; continue;
 }
 0x408c15 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x28u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408c29; continue; }
  pc = 0x408c1a; continue;
 }
 0x408c1a => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x408c26); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x408c29; continue;
 }
 0x408c29 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(4))), cpu.ecx); }
  if cpu.zf { pc = 0x408c49; continue; }
  pc = 0x408c36; continue;
 }
 0x408c36 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.edx); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408c11; continue; }
  pc = 0x408c49; continue;
 }
 0x408c49 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x24u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  cpu.push(0x408c69); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x28u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  cpu.push(0x408c81); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x408c87); f_0041e0e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x408c8a; continue;
 }
 0x408c8a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00408ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x408ca0); }
 let mut pc: u32 = 0x408ca0;
 loop { match pc {
 0x408ca0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408ce2; continue; }
  pc = 0x408cad; continue;
 }
 0x408cad => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x408ce2; continue; }
  pc = 0x408cba; continue;
 }
 0x408cba => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408ccd; continue; }
  pc = 0x408cbe; continue;
 }
 0x408cbe => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x408cca); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x408ccd; continue;
 }
 0x408ccd => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x408ce2; continue; }
  pc = 0x408cd8; continue;
 }
 0x408cd8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x408ce2); f_00408ac0(cpu);
  pc = 0x408ce2; continue;
 }
 0x408ce2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00408cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x408cf0); }
 let mut pc: u32 = 0x408cf0;
 loop { match pc {
 0x408cf0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x408dad; continue; }
  pc = 0x408d11; continue;
 }
 0x408d11 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x408d15; continue;
 }
 0x408d15 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408d27; continue; }
  pc = 0x408d22; continue;
 }
 0x408d22 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408d36; continue; }
  pc = 0x408d27; continue;
 }
 0x408d27 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x408d33); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x408d36; continue;
 }
 0x408d36 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.esi = v; }
  if cpu.zf { pc = 0x408d63; continue; }
  pc = 0x408d40; continue;
 }
 0x408d40 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x408d4b); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x408d63; continue; }
  pc = 0x408d52; continue;
 }
 0x408d52 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x408d15; continue; }
  pc = 0x408d5b; continue;
 }
 0x408d5b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x408d63 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x408d6d); f_00408ac0(cpu);
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x408dad; continue; }
  pc = 0x408d71; continue;
 }
 0x408d71 => {
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x408dad; continue; }
  pc = 0x408d7b; continue;
 }
 0x408d7b => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x408dad; continue; }
  pc = 0x408d85; continue;
 }
 0x408d85 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x408d9a; continue; }
  pc = 0x408d8b; continue;
 }
 0x408d8b => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x408d97); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x408d9a; continue;
 }
 0x408d9a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x408dad); f_0040a2d0(cpu);
  pc = 0x408dad; continue;
 }
 0x408dad => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00408dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x408dc0); }
 let mut pc: u32 = 0x408dc0;
 loop { match pc {
 0x408dc0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0e6bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x40cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1fu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x408df9); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0xb129ecu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebp; cpu.w32(0x424u32.wrapping_add(cpu.esp), v); }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x408e4d; continue; }
  pc = 0x408e12; continue;
 }
 0x408e12 => {
  cpu.push(0x408e17); f_00408470(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x424u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x408e46; continue; }
  pc = 0x408e2a; continue;
 }
 0x408e2a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebp); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x408e46; continue; }
  pc = 0x408e3b; continue;
 }
 0x408e3b => {
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x408e46; continue; }
  pc = 0x408e3f; continue;
 }
 0x408e3f => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x408e46); f_00405520(cpu);
  pc = 0x408e46; continue;
 }
 0x408e46 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40970a; continue;
 }
 0x408e4d => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.edx)), cpu.ebp); }
  if !cpu.zf { pc = 0x408e98; continue; }
  pc = 0x408e58; continue;
 }
 0x408e58 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x424u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x408e6f; continue;
 }
 0x408e6f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebp); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x409705; continue; }
  pc = 0x408e84; continue;
 }
 0x408e84 => {
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x408e8c; continue;
 }
 0x408e8c => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x408e93); f_00405520(cpu);
  pc = 0x409705; continue;
 }
 0x408e98 => {
  { cpu.sub32(cpu.r32(0x174u32.wrapping_add(cpu.ebx)), cpu.ebp); }
  if cpu.zf { pc = 0x408eb7; continue; }
  pc = 0x408ea0; continue;
 }
 0x408ea0 => {
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x408eb7; continue; }
  pc = 0x408eaa; continue;
 }
 0x408eaa => {
  { cpu.sub32(cpu.r32(0x204u32.wrapping_add(cpu.eax)), cpu.ebp); }
  if cpu.zf { pc = 0x408eb7; continue; }
  pc = 0x408eb2; continue;
 }
 0x408eb2 => {
  { let v: u8 = 0x1u8; cpu.w8(0x17u32.wrapping_add(cpu.esp), v); }
  pc = 0x408eb7; continue;
 }
 0x408eb7 => {
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x408ec4); f_0041f180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x408ef0; continue; }
  pc = 0x408ecb; continue;
 }
 0x408ecb => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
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
  pc = 0x408efd; continue;
 }
 0x408ef0 => {
  { let v: u32 = 0x100u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.stos(4, true); }
  pc = 0x408efd; continue;
 }
 0x408efd => {
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x40922a; continue; }
  pc = 0x408f09; continue;
 }
 0x408f09 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4df728u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x408f18); f_004c23ae(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v = 0x4df71cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x408f29); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x409043; continue; }
  pc = 0x408f34; continue;
 }
 0x408f34 => {
  { let v: u32 = 0x4df710u32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x408f62; continue; }
  pc = 0x408f3d; continue;
 }
 0x408f3d => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x408f49); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x40922a; continue;
 }
 0x408f62 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x408fbd; continue; }
  pc = 0x408f6a; continue;
 }
 0x408f6a => {
  { let v: u32 = 0x4df710u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x408f87); f_00441d00(cpu);
  { let v: u32 = 0x4df710u32; cpu.edi = v; }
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
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x40922a; continue;
 }
 0x408fbd => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4df710u32); }
  if cpu.zf { pc = 0x40922a; continue; }
  pc = 0x408fc9; continue;
 }
 0x408fc9 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x408fd2); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4df710u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x40901d; continue; }
  pc = 0x408fdf; continue;
 }
 0x408fdf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x4df710u32); }
  if cpu.cf { pc = 0x40901d; continue; }
  pc = 0x408fec; continue;
 }
 0x408fec => {
  { let v: u8 = cpu.r8(0x4df710u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x4df710u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40913f; continue; }
  pc = 0x409003; continue;
 }
 0x409003 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x4df710u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x409003; continue; }
  pc = 0x409018; continue;
 }
 0x409018 => {
  pc = 0x40913f; continue;
 }
 0x40901d => {
  { let v: u32 = 0x4df710u32; cpu.edi = v; }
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
  cpu.push(0x40903c); f_00441d00(cpu);
  { let v: u32 = 0x4df710u32; cpu.edi = v; }
  pc = 0x4090b3; continue;
 }
 0x409043 => {
  { let v = 0x4df700u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x40904e); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x409155; continue; }
  pc = 0x409059; continue;
 }
 0x409059 => {
  { let v: u32 = 0x4df6f4u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x409087; continue; }
  pc = 0x409062; continue;
 }
 0x409062 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40906e); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40922a; continue;
 }
 0x409087 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4090e4; continue; }
  pc = 0x40908f; continue;
 }
 0x40908f => {
  { let v: u32 = 0x4df6f4u32; cpu.edi = v; }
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
  cpu.push(0x4090ae); f_00441d00(cpu);
  { let v: u32 = 0x4df6f4u32; cpu.edi = v; }
  pc = 0x4090b3; continue;
 }
 0x4090b3 => {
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x40922a; continue;
 }
 0x4090e4 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4df6f4u32); }
  if cpu.zf { pc = 0x40922a; continue; }
  pc = 0x4090f0; continue;
 }
 0x4090f0 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4090f9); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4df6f4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x40908f; continue; }
  pc = 0x409106; continue;
 }
 0x409106 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x4df6f4u32); }
  if cpu.cf { pc = 0x40908f; continue; }
  pc = 0x409117; continue;
 }
 0x409117 => {
  { let v: u8 = cpu.r8(0x4df6f4u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x4df6f4u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40913f; continue; }
  pc = 0x40912a; continue;
 }
 0x40912a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x4df6f4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40912a; continue; }
  pc = 0x40913f; continue;
 }
 0x40913f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x40922a; continue;
 }
 0x409155 => {
  { let v = 0x4df6ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x409160); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40917c; continue; }
  pc = 0x409167; continue;
 }
 0x409167 => {
  { let v = 0x4df728u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x409172); f_004c23ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x40922a; continue;
 }
 0x40917c => {
  { let v = 0x4df6e0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x409187); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4091b4; continue; }
  pc = 0x40918e; continue;
 }
 0x40918e => {
  cpu.push(0x409193); f_00408470(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x424u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x4091aa; continue;
 }
 0x4091aa => {
  cpu.push(0x4091af); f_004053c0(cpu);
  pc = 0x409705; continue;
 }
 0x4091b4 => {
  { let v = 0x4df6d8u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x4091bf); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4091ee; continue; }
  pc = 0x4091c6; continue;
 }
 0x4091c6 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x4091cd); f_00408830(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x424u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x4091e4; continue;
 }
 0x4091e4 => {
  cpu.push(0x4091e9); f_004053c0(cpu);
  pc = 0x409705; continue;
 }
 0x4091ee => {
  { let v = 0x4df6d0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x4091f9); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x409228; continue; }
  pc = 0x409200; continue;
 }
 0x409200 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x409207); f_00408840(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x424u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x40921e; continue;
 }
 0x40921e => {
  cpu.push(0x409223); f_004053c0(cpu);
  pc = 0x409705; continue;
 }
 0x409228 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x40922a; continue;
 }
 0x40922a => {
  { let v: u8 = cpu.r8(0x17u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  if !cpu.zf { pc = 0x4093c7; continue; }
  pc = 0x40923c; continue;
 }
 0x40923c => {
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40925f; continue; }
  pc = 0x409247; continue;
 }
 0x409247 => {
  { cpu.sub32(cpu.ecx, 0x84u32); }
  if cpu.zf { pc = 0x409317; continue; }
  pc = 0x409253; continue;
 }
 0x409253 => {
  { cpu.sub32(cpu.ecx, 0x85u32); }
  if cpu.zf { pc = 0x409317; continue; }
  pc = 0x40925f; continue;
 }
 0x40925f => {
  { cpu.sub32(cpu.ecx, 0xb8u32); }
  if cpu.zf { pc = 0x409317; continue; }
  pc = 0x40926b; continue;
 }
 0x40926b => {
  { cpu.sub32(cpu.ecx, 0xb7u32); }
  if cpu.zf { pc = 0x409317; continue; }
  pc = 0x409277; continue;
 }
 0x409277 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409302; continue; }
  pc = 0x40927f; continue;
 }
 0x40927f => {
  { cpu.sub32(cpu.ecx, 0x87u32); }
  if cpu.zf { pc = 0x40928f; continue; }
  pc = 0x409287; continue;
 }
 0x409287 => {
  { cpu.sub32(cpu.ecx, 0x86u32); }
  if !cpu.zf { pc = 0x409302; continue; }
  pc = 0x40928f; continue;
 }
 0x40928f => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4093a6; continue; }
  pc = 0x40929d; continue;
 }
 0x40929d => {
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4093a6; continue; }
  pc = 0x4092ab; continue;
 }
 0x4092ab => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4092c0; continue; }
  pc = 0x4092b8; continue;
 }
 0x4092b8 => {
  { cpu.sub32(cpu.ecx, 0x86u32); }
  if cpu.zf { pc = 0x4092da; continue; }
  pc = 0x4092c0; continue;
 }
 0x4092c0 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4096b4; continue; }
  pc = 0x4092c9; continue;
 }
 0x4092c9 => {
  { cpu.sub32(cpu.r32(0x42cu32.wrapping_add(cpu.esp)), 0x87u32); }
  if !cpu.zf { pc = 0x4096b4; continue; }
  pc = 0x4092da; continue;
 }
 0x4092da => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x4092ef; continue; }
  pc = 0x4092e0; continue;
 }
 0x4092e0 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4092ec); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4092ef; continue;
 }
 0x4092ef => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x4096af; continue;
 }
 0x409302 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x4096b4; continue; }
  pc = 0x40930a; continue;
 }
 0x40930a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x409312); f_00408cf0(cpu);
  pc = 0x4096b4; continue;
 }
 0x409317 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x409349; continue; }
  pc = 0x409326; continue;
 }
 0x409326 => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  pc = 0x40932f; continue;
 }
 0x40932f => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.esi); }
  if cpu.zf { pc = 0x409342; continue; }
  pc = 0x409333; continue;
 }
 0x409333 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x40932f; continue; }
  pc = 0x40933b; continue;
 }
 0x40933b => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x40937d; continue;
 }
 0x409342 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x409350; continue; }
  pc = 0x409349; continue;
 }
 0x409349 => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x40937d; continue;
 }
 0x409350 => {
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x84u32); }
  if cpu.zf { pc = 0x409374; continue; }
  pc = 0x40935e; continue;
 }
 0x40935e => {
  { cpu.sub32(cpu.eax, 0xb8u32); }
  if cpu.zf { pc = 0x409374; continue; }
  pc = 0x409365; continue;
 }
 0x409365 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40937d; continue; }
  pc = 0x40936d; continue;
 }
 0x40936d => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x40937d; continue;
 }
 0x409374 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x40937d; continue; }
  pc = 0x40937a; continue;
 }
 0x40937a => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  pc = 0x40937d; continue;
 }
 0x40937d => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x409386; continue; }
  pc = 0x409381; continue;
 }
 0x409381 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x28u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x409395; continue; }
  pc = 0x409386; continue;
 }
 0x409386 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x409392); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x409395; continue;
 }
 0x409395 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x4093a6); f_00408ac0(cpu);
  pc = 0x4093a6; continue;
 }
 0x4093a6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x424u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x4093bd; continue;
 }
 0x4093bd => {
  cpu.push(0x4093c2); f_004053c0(cpu);
  pc = 0x409705; continue;
 }
 0x4093c7 => {
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40943b; continue; }
  pc = 0x4093d2; continue;
 }
 0x4093d2 => {
  { cpu.sub32(cpu.ecx, 0x86u32); }
  if cpu.zf { pc = 0x4093e2; continue; }
  pc = 0x4093da; continue;
 }
 0x4093da => {
  { cpu.sub32(cpu.ecx, 0x87u32); }
  if !cpu.zf { pc = 0x40943b; continue; }
  pc = 0x4093e2; continue;
 }
 0x4093e2 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x409402; continue; }
  pc = 0x4093ef; continue;
 }
 0x4093ef => {
  { cpu.sub32(cpu.ecx, 0x87u32); }
  if !cpu.zf { pc = 0x409402; continue; }
  pc = 0x4093f7; continue;
 }
 0x4093f7 => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x409425; continue;
 }
 0x409402 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4096b4; continue; }
  pc = 0x40940b; continue;
 }
 0x40940b => {
  { cpu.sub32(cpu.r32(0x42cu32.wrapping_add(cpu.esp)), 0x86u32); }
  if !cpu.zf { pc = 0x4096b4; continue; }
  pc = 0x40941c; continue;
 }
 0x40941c => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x409425; continue;
 }
 0x409425 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40942c); f_00408ac0(cpu);
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x4096af; continue;
 }
 0x40943b => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40945f; continue; }
  pc = 0x40943f; continue;
 }
 0x40943f => {
  { cpu.sub32(cpu.ecx, 0x84u32); }
  if cpu.zf { pc = 0x4095dc; continue; }
  pc = 0x40944b; continue;
 }
 0x40944b => {
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x85u32); }
  if cpu.zf { pc = 0x4095dc; continue; }
  pc = 0x40945d; continue;
 }
 0x40945d => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x40945f; continue;
 }
 0x40945f => {
  { cpu.sub32(cpu.ecx, 0xb8u32); }
  if cpu.zf { pc = 0x4095dc; continue; }
  pc = 0x40946b; continue;
 }
 0x40946b => {
  { cpu.sub32(cpu.r32(0x42cu32.wrapping_add(cpu.esp)), 0xb7u32); }
  if cpu.zf { pc = 0x4095dc; continue; }
  pc = 0x40947c; continue;
 }
 0x40947c => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x40949c; continue; }
  pc = 0x409480; continue;
 }
 0x409480 => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x409491); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4095dc; continue; }
  pc = 0x40949c; continue;
 }
 0x40949c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x409570; continue; }
  pc = 0x4094a8; continue;
 }
 0x4094a8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409570; continue; }
  pc = 0x4094b3; continue;
 }
 0x4094b3 => {
  { let v: u32 = 0x4df710u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40950c; continue; }
  pc = 0x4094bc; continue;
 }
 0x4094bc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  pc = 0x4094c0; continue;
 }
 0x4094c0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x4094e4; continue; }
  pc = 0x4094c8; continue;
 }
 0x4094c8 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4094e0; continue; }
  pc = 0x4094cc; continue;
 }
 0x4094cc => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x4094e4; continue; }
  pc = 0x4094d6; continue;
 }
 0x4094d6 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4094c0; continue; }
  pc = 0x4094e0; continue;
 }
 0x4094e0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4094e9; continue;
 }
 0x4094e4 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x4094e9; continue;
 }
 0x4094e9 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x40950c; continue; }
  pc = 0x4094f2; continue;
 }
 0x4094f2 => {
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4096b4; continue; }
  pc = 0x409500; continue;
 }
 0x409500 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x409507); f_00409e50(cpu);
  pc = 0x4096b4; continue;
 }
 0x40950c => {
  { let v: u32 = 0x4df6f4u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4096b4; continue; }
  pc = 0x409519; continue;
 }
 0x409519 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x4df6f4u32; cpu.esi = v; }
  pc = 0x409520; continue;
 }
 0x409520 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x409544; continue; }
  pc = 0x409528; continue;
 }
 0x409528 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x409540; continue; }
  pc = 0x40952c; continue;
 }
 0x40952c => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x409544; continue; }
  pc = 0x409536; continue;
 }
 0x409536 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x409520; continue; }
  pc = 0x409540; continue;
 }
 0x409540 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x409549; continue;
 }
 0x409544 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x409549; continue;
 }
 0x409549 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4096b4; continue; }
  pc = 0x409556; continue;
 }
 0x409556 => {
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4096b4; continue; }
  pc = 0x409564; continue;
 }
 0x409564 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40956b); f_0040a090(cpu);
  pc = 0x4096b4; continue;
 }
 0x409570 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x409581; continue; }
  pc = 0x409574; continue;
 }
 0x409574 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40957c); f_00408cf0(cpu);
  pc = 0x4096b4; continue;
 }
 0x409581 => {
  { let v: u32 = cpu.r32(0x430u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x409596); f_0041fe20(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x424u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x4095b0; continue;
 }
 0x4095b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x409705; continue; }
  pc = 0x4095c5; continue;
 }
 0x4095c5 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x4095cd; continue;
 }
 0x4095cd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4096fc; continue; }
  pc = 0x4095d7; continue;
 }
 0x4095d7 => {
  pc = 0x4096f3; continue;
 }
 0x4095dc => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x204u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x409635; continue; }
  pc = 0x4095f5; continue;
 }
 0x4095f5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x424u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x40960c; continue;
 }
 0x40960c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x409705; continue; }
  pc = 0x409621; continue;
 }
 0x409621 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x409629; continue;
 }
 0x409629 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x409630); f_00405520(cpu);
  pc = 0x409705; continue;
 }
 0x409635 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40963b); f_004031d0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x409648; continue; }
  pc = 0x409641; continue;
 }
 0x409641 => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x40967f; continue;
 }
 0x409648 => {
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x84u32); }
  if cpu.zf { pc = 0x409670; continue; }
  pc = 0x409656; continue;
 }
 0x409656 => {
  { cpu.sub32(cpu.eax, 0xb8u32); }
  if cpu.zf { pc = 0x409670; continue; }
  pc = 0x40965d; continue;
 }
 0x40965d => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.edx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40967f; continue; }
  pc = 0x409669; continue;
 }
 0x409669 => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x40967f; continue;
 }
 0x409670 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x40967f; continue; }
  pc = 0x409676; continue;
 }
 0x409676 => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  pc = 0x40967f; continue;
 }
 0x40967f => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x18u32); cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x409691; continue; }
  pc = 0x40968c; continue;
 }
 0x40968c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4096a0; continue; }
  pc = 0x409691; continue;
 }
 0x409691 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40969d); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4096a0; continue;
 }
 0x4096a0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x4096af; continue;
 }
 0x4096af => {
  cpu.push(0x4096b4); f_0040a2d0(cpu);
  pc = 0x4096b4; continue;
 }
 0x4096b4 => {
  { let v = 0x40a00000u32; cpu.push(v); }
  { let v = 0x500ab8u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x4096c5); f_00437910(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x424u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x4096d8; continue;
 }
 0x4096d8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x409705; continue; }
  pc = 0x4096e9; continue;
 }
 0x4096e9 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x409705; continue; }
  pc = 0x4096ed; continue;
 }
 0x4096ed => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4096fc; continue; }
  pc = 0x4096f3; continue;
 }
 0x4096f3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4096f9); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4096fc; continue;
 }
 0x4096fc => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x409702); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x409705; continue;
 }
 0x409705 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x40970a; continue;
 }
 0x40970a => {
  { let v: u32 = cpu.r32(0x41cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x418u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00409730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x409730); }
 let mut pc: u32 = 0x409730;
 loop { match pc {
 0x409730 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0ea0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x409755); f_0049d320(cpu);
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x40a710u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = 0x164u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x10u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x40977b); f_004c2140(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x204u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x208u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x4d5398u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4097b6); f_0049e800(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004097d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4097d0); }
 let mut pc: u32 = 0x4097d0;
 loop { match pc {
 0x4097d0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x4097d8); f_004097f0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x4097e8; continue; }
  pc = 0x4097df; continue;
 }
 0x4097df => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4097e5); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x4097e8; continue;
 }
 0x4097e8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004097f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4097f0); }
 let mut pc: u32 = 0x4097f0;
 loop { match pc {
 0x4097f0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0eb8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d5398u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = 0x164u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = 0x10u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x409830); f_004c21c2(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40983f); f_0049d760(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00409850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x409850); }
 let mut pc: u32 = 0x409850;
 loop { match pc {
 0x409850 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.edi)), cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x4098c6; continue; }
  pc = 0x409878; continue;
 }
 0x409878 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x409881; continue; }
  pc = 0x40987c; continue;
 }
 0x40987c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x409890; continue; }
  pc = 0x409881; continue;
 }
 0x409881 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40988d); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x409890; continue;
 }
 0x409890 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x4098ad; continue; }
  pc = 0x4098a7; continue;
 }
 0x4098a7 => {
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x4098af; continue;
 }
 0x4098ad => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x4098af; continue;
 }
 0x4098af => {
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.edi))); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x409878; continue; }
  pc = 0x4098c6; continue;
 }
 0x4098c6 => {
  { let v: u32 = cpu.r32(0x500bf4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4098f6; continue; }
  pc = 0x4098d0; continue;
 }
 0x4098d0 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = 0x4df6b0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.push(0x4098f4); cpu.call(t);
  pc = 0x409933; continue;
 }
 0x4098f6 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x409926; continue; }
  pc = 0x4098fa; continue;
 }
 0x4098fa => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x4df6b0u32; cpu.push(v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.push(0x409924); cpu.call(t);
  pc = 0x409933; continue;
 }
 0x409926 => {
  { let v = 0x4df72cu32; cpu.push(v); }
  cpu.push(0x409930); f_0042d2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x409933; continue;
 }
 0x409933 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409941; continue; }
  pc = 0x40993b; continue;
 }
 0x40993b => {
  { let v: u32 = cpu.eax; cpu.w32(0x20cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x409941; continue;
 }
 0x409941 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00409950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x409950); }
 let mut pc: u32 = 0x409950;
 loop { match pc {
 0x409950 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0ed8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x54u32); cpu.esp = v; }
  { let v = (cpu.r32(0x9b2178u32) as i32 as f64); cpu.fpush(v); }
  { let v = (cpu.r32(0x9b2174u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x409999); f_0049e700(cpu);
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4099e7; continue; }
  pc = 0x4099a8; continue;
 }
 0x4099a8 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  { let v = cpu.ecx; cpu.push(v); }
  if cpu.zf { pc = 0x4099c8; continue; }
  pc = 0x4099b3; continue;
 }
 0x4099b3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x9b21b0u32); cpu.push(0x4099c3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x4099e7; continue;
 }
 0x4099c8 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x9b21acu32); cpu.push(0x4099e4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x4099e7; continue;
 }
 0x4099e7 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x409e1e; continue; }
  pc = 0x4099ff; continue;
 }
 0x4099ff => {
  pc = 0x409a03; continue;
 }
 0x409a01 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x409a03; continue;
 }
 0x409a03 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x409a0c; continue; }
  pc = 0x409a07; continue;
 }
 0x409a07 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x1cu32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x409a1b; continue; }
  pc = 0x409a0c; continue;
 }
 0x409a0c => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x409a18); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x409a1b; continue;
 }
 0x409a1b => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x409b39; continue; }
  pc = 0x409a2d; continue;
 }
 0x409a2d => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x409b39; continue; }
  pc = 0x409a36; continue;
 }
 0x409a36 => {
  { cpu.sub32(cpu.r32(0xd8u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if cpu.zf { pc = 0x409b39; continue; }
  pc = 0x409a42; continue;
 }
 0x409a42 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x409a67); f_00407200(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x409aa8; continue; }
  pc = 0x409a72; continue;
 }
 0x409a72 => {
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) / (cpu.r32(0x18u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x409a91; continue; }
  pc = 0x409a87; continue;
 }
 0x409a87 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  pc = 0x409aac; continue;
 }
 0x409a91 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x4d53e8u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x409aac; continue; }
  pc = 0x409a9e; continue;
 }
 0x409a9e => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4d53e8u32); cpu.fpush(v); }
  pc = 0x409aac; continue;
 }
 0x409aa8 => {
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x409aac; continue;
 }
 0x409aac => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x409af6; continue; }
  pc = 0x409ab7; continue;
 }
 0x409ab7 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x409af6; continue; }
  pc = 0x409abc; continue;
 }
 0x409abc => {
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x4d53e8u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x409b2b; continue;
 }
 0x409af6 => {
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x409b2b; continue;
 }
 0x409b2b => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0xc98798u32); cpu.push(0x409b36); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  pc = 0x409b39; continue;
 }
 0x409b39 => {
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x409b70; continue; }
  pc = 0x409b43; continue;
 }
 0x409b43 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x9b21acu32); cpu.push(0x409b6d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x409b70; continue;
 }
 0x409b70 => {
  { cpu.sub32(cpu.r32(0x204u32.wrapping_add(cpu.ebp)), cpu.esi); }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x409bbe; continue; }
  pc = 0x409b7d; continue;
 }
 0x409b7d => {
  { let v: u32 = cpu.r32(0xdcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409bbe; continue; }
  pc = 0x409b87; continue;
 }
 0x409b87 => {
  { let v: u8 = cpu.r8(0x3cu32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x409bbe; continue; }
  pc = 0x409b8e; continue;
 }
 0x409b8e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x9b21acu32); cpu.push(0x409bbb); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x409bbe; continue;
 }
 0x409bbe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x409bc9); f_004070b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409db3; continue; }
  pc = 0x409bd4; continue;
 }
 0x409bd4 => {
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xc98748u32); cpu.push(0x409be3); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x409c96; continue; }
  pc = 0x409c0e; continue;
 }
 0x409c0e => {
  { let v: u32 = cpu.r32(0xc8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x409c56; continue; }
  pc = 0x409c17; continue;
 }
 0x409c17 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x409c96; continue; }
  pc = 0x409c1a; continue;
 }
 0x409c1a => {
  { let v = (cpu.r32(0x9b2168u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53e4u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xa4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xa8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0xacu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x409c96; continue;
 }
 0x409c56 => {
  { let v = (cpu.r32(0x9b2168u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53e4u32); cpu.set_st(0, v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xa4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xa8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xacu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x409c96; continue;
 }
 0x409c96 => {
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xc987c4u32); cpu.push(0x409ca7); cpu.call(t);
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x4d53e0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x60u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53dcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x409cf3; continue; }
  pc = 0x409ced; continue;
 }
 0x409ced => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x409cf3; continue;
 }
 0x409cf3 => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x409d10; continue; }
  pc = 0x409d0a; continue;
 }
 0x409d0a => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x409d10; continue;
 }
 0x409d10 => {
  { let v = cpu.st(0) * cpu.rf32(0x94u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53d8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0xbcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x409d5e); f_00409e40(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xb0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x409d6a); f_00409e40(cpu);
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x38u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x34u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x30u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x409dac); f_00407dd0(cpu);
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  pc = 0x409db3; continue;
 }
 0x409db3 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x409dba); f_0049ee80(cpu);
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x409dff; continue; }
  pc = 0x409dbe; continue;
 }
 0x409dbe => {
  { let v: u32 = cpu.r32(0xdcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409dff; continue; }
  pc = 0x409dc8; continue;
 }
 0x409dc8 => {
  { let v: u8 = cpu.r8(0x3cu32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x409dff; continue; }
  pc = 0x409dcf; continue;
 }
 0x409dcf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x9b21acu32); cpu.push(0x409dfc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x409dff; continue;
 }
 0x409dff => {
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { cpu.sub32(cpu.edi, cpu.r32(0x1cu32.wrapping_add(cpu.esi))); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x409a01; continue; }
  pc = 0x409e1e; continue;
 }
 0x409e1e => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x60u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00409e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x409e40); }
 let mut pc: u32 = 0x409e40;
 loop { match pc {
 0x409e40 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00409e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x409e50); }
 let mut pc: u32 = 0x409e50;
 loop { match pc {
 0x409e50 => {
  { let v: u8 = cpu.r8(0xb129ecu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_sub(0x408u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  if cpu.zf { pc = 0x409e73; continue; }
  pc = 0x409e63; continue;
 }
 0x409e63 => {
  cpu.push(0x409e68); f_00408470(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x408u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x409e73 => {
  { let v: u32 = cpu.r32(0x208u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40a077; continue; }
  pc = 0x409e81; continue;
 }
 0x409e81 => {
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x409eac; continue; }
  pc = 0x409e8b; continue;
 }
 0x409e8b => {
  { let v = 0x500ab8u32; cpu.push(v); }
  cpu.push(0x409e95); f_004379a0(cpu);
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x40a00000u32; cpu.push(v); }
  { let v = 0x500ab8u32; cpu.push(v); }
  cpu.push(0x409eac); f_0040a690(cpu);
  pc = 0x409eac; continue;
 }
 0x409eac => {
  { let v: u32 = cpu.r32(0x414u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409f54; continue; }
  pc = 0x409ebb; continue;
 }
 0x409ebb => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0xb2u32; cpu.push(v); }
  cpu.push(0x409ec6); f_0041f180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409ef2; continue; }
  pc = 0x409ecd; continue;
 }
 0x409ecd => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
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
  pc = 0x409eff; continue;
 }
 0x409ef2 => {
  { let v: u32 = 0x100u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.stos(4, true); }
  pc = 0x409eff; continue;
 }
 0x409eff => {
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x409f54; continue; }
  pc = 0x409f08; continue;
 }
 0x409f08 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4df728u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x409f17); f_004c23ae(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = 0x4df71cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x409f24); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x409f54; continue; }
  pc = 0x409f2b; continue;
 }
 0x409f2b => {
  { let v = 0x4df700u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x409f36); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40a077; continue; }
  pc = 0x409f41; continue;
 }
 0x409f41 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x409f49); f_0040a090(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x408u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x409f54 => {
  { let v: u32 = cpu.r32(0x208u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x409f65); f_004070b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40a064; continue; }
  pc = 0x409f70; continue;
 }
 0x409f70 => {
  { let v: u32 = cpu.r32(0x208u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.eax)), 0x10u8); }
  if !cpu.zf { pc = 0x40a064; continue; }
  pc = 0x409f80; continue;
 }
 0x409f80 => {
  { let v: u8 = cpu.r8(0x3du32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x409fc9; continue; }
  pc = 0x409f87; continue;
 }
 0x409f87 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x409f9c); f_00407200(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x409fc9; continue; }
  pc = 0x409fa7; continue;
 }
 0x409fa7 => {
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40a077; continue; }
  pc = 0x409fb5; continue;
 }
 0x409fb5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x409fbe); f_00408860(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x408u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x409fc9 => {
  { let v: u32 = cpu.r32(0x208u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x409fe9; continue; }
  pc = 0x409fd6; continue;
 }
 0x409fd6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x409fe9; continue; }
  pc = 0x409fdd; continue;
 }
 0x409fdd => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df79cu32; cpu.push(v); }
  pc = 0x40a020; continue;
 }
 0x409fe9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x409ffe; continue; }
  pc = 0x409ff1; continue;
 }
 0x409ff1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df788u32; cpu.push(v); }
  pc = 0x40a020; continue;
 }
 0x409ffe => {
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x40a010; continue; }
  pc = 0x40a003; continue;
 }
 0x40a003 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df774u32; cpu.push(v); }
  pc = 0x40a020; continue;
 }
 0x40a010 => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x409fa7; continue; }
  pc = 0x40a015; continue;
 }
 0x40a015 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df768u32; cpu.push(v); }
  pc = 0x40a020; continue;
 }
 0x40a020 => {
  cpu.push(0x40a025); f_0043d610(cpu);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x9b21fcu32); cpu.push(0x40a02c); cpu.call(t);
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40a040; continue; }
  pc = 0x40a039; continue;
 }
 0x40a039 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40a040); f_00408860(cpu);
  pc = 0x40a040; continue;
 }
 0x40a040 => {
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40a077; continue; }
  pc = 0x40a04a; continue;
 }
 0x40a04a => {
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40a077; continue; }
  pc = 0x40a054; continue;
 }
 0x40a054 => {
  cpu.push(0x40a059); f_00408470(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x408u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x40a064 => {
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40a077; continue; }
  pc = 0x40a06e; continue;
 }
 0x40a06e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40a077); f_00408860(cpu);
  pc = 0x40a077; continue;
 }
 0x40a077 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x408u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a090); }
 let mut pc: u32 = 0x40a090;
 loop { match pc {
 0x40a090 => {
  { let v: u8 = cpu.r8(0xb129ecu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_sub(0x408u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  if cpu.zf { pc = 0x40a0b3; continue; }
  pc = 0x40a0a3; continue;
 }
 0x40a0a3 => {
  cpu.push(0x40a0a8); f_00408470(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x408u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x40a0b3 => {
  { let v: u32 = cpu.r32(0x208u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40a2b7; continue; }
  pc = 0x40a0c1; continue;
 }
 0x40a0c1 => {
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40a0ec; continue; }
  pc = 0x40a0cb; continue;
 }
 0x40a0cb => {
  { let v = 0x500ab8u32; cpu.push(v); }
  cpu.push(0x40a0d5); f_004379a0(cpu);
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x40a00000u32; cpu.push(v); }
  { let v = 0x500ab8u32; cpu.push(v); }
  cpu.push(0x40a0ec); f_0040a690(cpu);
  pc = 0x40a0ec; continue;
 }
 0x40a0ec => {
  { let v: u32 = cpu.r32(0x414u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40a194; continue; }
  pc = 0x40a0fb; continue;
 }
 0x40a0fb => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0xb3u32; cpu.push(v); }
  cpu.push(0x40a106); f_0041f180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40a132; continue; }
  pc = 0x40a10d; continue;
 }
 0x40a10d => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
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
  pc = 0x40a13f; continue;
 }
 0x40a132 => {
  { let v: u32 = 0x100u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.stos(4, true); }
  pc = 0x40a13f; continue;
 }
 0x40a13f => {
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x40a194; continue; }
  pc = 0x40a148; continue;
 }
 0x40a148 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4df728u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40a157); f_004c23ae(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = 0x4df700u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40a164); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40a194; continue; }
  pc = 0x40a16b; continue;
 }
 0x40a16b => {
  { let v = 0x4df71cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40a176); f_00441910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40a2b7; continue; }
  pc = 0x40a181; continue;
 }
 0x40a181 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40a189); f_00409e50(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x408u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x40a194 => {
  { let v: u32 = cpu.r32(0x208u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40a1a5); f_004070b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40a2a4; continue; }
  pc = 0x40a1b0; continue;
 }
 0x40a1b0 => {
  { let v: u32 = cpu.r32(0x208u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.eax)), 0x10u8); }
  if !cpu.zf { pc = 0x40a2a4; continue; }
  pc = 0x40a1c0; continue;
 }
 0x40a1c0 => {
  { let v: u8 = cpu.r8(0x3du32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40a209; continue; }
  pc = 0x40a1c7; continue;
 }
 0x40a1c7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40a1dc); f_00407200(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40a209; continue; }
  pc = 0x40a1e7; continue;
 }
 0x40a1e7 => {
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40a2b7; continue; }
  pc = 0x40a1f5; continue;
 }
 0x40a1f5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40a1fe); f_00408860(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x408u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x40a209 => {
  { let v: u32 = cpu.r32(0x208u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40a229; continue; }
  pc = 0x40a216; continue;
 }
 0x40a216 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x40a229; continue; }
  pc = 0x40a21d; continue;
 }
 0x40a21d => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df79cu32; cpu.push(v); }
  pc = 0x40a260; continue;
 }
 0x40a229 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x40a23e; continue; }
  pc = 0x40a231; continue;
 }
 0x40a231 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df788u32; cpu.push(v); }
  pc = 0x40a260; continue;
 }
 0x40a23e => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x40a250; continue; }
  pc = 0x40a243; continue;
 }
 0x40a243 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df7a0u32; cpu.push(v); }
  pc = 0x40a260; continue;
 }
 0x40a250 => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x40a1e7; continue; }
  pc = 0x40a255; continue;
 }
 0x40a255 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df768u32; cpu.push(v); }
  pc = 0x40a260; continue;
 }
 0x40a260 => {
  cpu.push(0x40a265); f_0043d610(cpu);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x9b21fcu32); cpu.push(0x40a26c); cpu.call(t);
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40a280; continue; }
  pc = 0x40a279; continue;
 }
 0x40a279 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40a280); f_00408860(cpu);
  pc = 0x40a280; continue;
 }
 0x40a280 => {
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40a2b7; continue; }
  pc = 0x40a28a; continue;
 }
 0x40a28a => {
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40a2b7; continue; }
  pc = 0x40a294; continue;
 }
 0x40a294 => {
  cpu.push(0x40a299); f_00408470(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x408u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x40a2a4 => {
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40a2b7; continue; }
  pc = 0x40a2ae; continue;
 }
 0x40a2ae => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40a2b7); f_00408860(cpu);
  pc = 0x40a2b7; continue;
 }
 0x40a2b7 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x408u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a2d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a2d0); }
 let mut pc: u32 = 0x40a2d0;
 loop { match pc {
 0x40a2d0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40a30a; continue; }
  pc = 0x40a2e9; continue;
 }
 0x40a2e9 => {
  { let v = 0x500ab8u32; cpu.push(v); }
  cpu.push(0x40a2f3); f_004379a0(cpu);
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x40a00000u32; cpu.push(v); }
  { let v = 0x500ab8u32; cpu.push(v); }
  cpu.push(0x40a30a); f_0040a690(cpu);
  pc = 0x40a30a; continue;
 }
 0x40a30a => {
  { let v: u32 = cpu.r32(0x20cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x204u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x208u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x40a32b; continue; }
  pc = 0x40a324; continue;
 }
 0x40a324 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x40a32b); f_00408860(cpu);
  pc = 0x40a32b; continue;
 }
 0x40a32b => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40a3cf; continue; }
  pc = 0x40a337; continue;
 }
 0x40a337 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.edi)), cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x40a3cf; continue; }
  pc = 0x40a34b; continue;
 }
 0x40a34b => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40a354; continue; }
  pc = 0x40a34f; continue;
 }
 0x40a34f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40a363; continue; }
  pc = 0x40a354; continue;
 }
 0x40a354 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40a360); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40a363; continue;
 }
 0x40a363 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.zf { pc = 0x40a38b; continue; }
  pc = 0x40a372; continue;
 }
 0x40a372 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40a34b; continue; }
  pc = 0x40a38b; continue;
 }
 0x40a38b => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40a3cf; continue; }
  pc = 0x40a38f; continue;
 }
 0x40a38f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  cpu.push(0x40a3ad); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  cpu.push(0x40a3c6); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40a3cc); f_0041e0e0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x40a3cf; continue;
 }
 0x40a3cf => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a3e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a3e0); }
 let mut pc: u32 = 0x40a3e0;
 loop { match pc {
 0x40a3e0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  cpu.push(0x40a404); f_004a00d0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x40a49d; continue; }
  pc = 0x40a423; continue;
 }
 0x40a423 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40a42c; continue; }
  pc = 0x40a427; continue;
 }
 0x40a427 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x1cu32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40a43b; continue; }
  pc = 0x40a42c; continue;
 }
 0x40a42c => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40a438); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40a43b; continue;
 }
 0x40a43b => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x40a482; continue; }
  pc = 0x40a453; continue;
 }
 0x40a453 => {
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x40a482; continue; }
  pc = 0x40a461; continue;
 }
 0x40a461 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x40a482; continue; }
  pc = 0x40a470; continue;
 }
 0x40a470 => {
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x40a49b; continue; }
  pc = 0x40a482; continue;
 }
 0x40a482 => {
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { cpu.sub32(cpu.edi, cpu.r32(0x1cu32.wrapping_add(cpu.esi))); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40a423; continue; }
  pc = 0x40a499; continue;
 }
 0x40a499 => {
  pc = 0x40a49d; continue;
 }
 0x40a49b => {
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  pc = 0x40a49d; continue;
 }
 0x40a49d => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x204u32.wrapping_add(cpu.ebx))); }
  if cpu.zf { pc = 0x40a4b3; continue; }
  pc = 0x40a4a5; continue;
 }
 0x40a4a5 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x40a4b3; continue; }
  pc = 0x40a4a9; continue;
 }
 0x40a4a9 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40a4b3); f_0040a2d0(cpu);
  pc = 0x40a4b3; continue;
 }
 0x40a4b3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a4c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a4c0); }
 let mut pc: u32 = 0x40a4c0;
 loop { match pc {
 0x40a4c0 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40a4c9); f_0040a2d0(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a4d0); }
 let mut pc: u32 = 0x40a4d0;
 loop { match pc {
 0x40a4d0 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4d53ecu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x40a526; continue; }
  pc = 0x40a4f5; continue;
 }
 0x40a4f5 => {
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x40a50b; continue; }
  pc = 0x40a4ff; continue;
 }
 0x40a4ff => {
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x40a50b => {
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x40a526; continue;
 }
 0x40a526 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a530); }
 let mut pc: u32 = 0x40a530;
 loop { match pc {
 0x40a530 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x40a547; continue; }
  pc = 0x40a53b; continue;
 }
 0x40a53b => {
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x40a547 => {
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a570); }
 let mut pc: u32 = 0x40a570;
 loop { match pc {
 0x40a570 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x40a594; continue; }
  pc = 0x40a57b; continue;
 }
 0x40a57b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x40a58e; continue; }
  pc = 0x40a584; continue;
 }
 0x40a584 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x40a58e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x40a594; continue;
 }
 0x40a594 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a5b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a5b0); }
 let mut pc: u32 = 0x40a5b0;
 loop { match pc {
 0x40a5b0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x4d5344u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x40a5f8; continue; }
  pc = 0x40a5c2; continue;
 }
 0x40a5c2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if !cpu.zf { pc = 0x40a5dd; continue; }
  pc = 0x40a5c9; continue;
 }
 0x40a5c9 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if !cpu.zf { pc = 0x40a5d7; continue; }
  pc = 0x40a5d2; continue;
 }
 0x40a5d2 => {
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x40a5f5; continue;
 }
 0x40a5d7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x40a5dd; continue;
 }
 0x40a5dd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x40a5f5; continue;
 }
 0x40a5f5 => {
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x40a5f8; continue;
 }
 0x40a5f8 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x40a608; continue; }
  pc = 0x40a5ff; continue;
 }
 0x40a5ff => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40a605); f_004c2085(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x40a608; continue;
 }
 0x40a608 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a610); }
 let mut pc: u32 = 0x40a610;
 loop { match pc {
 0x40a610 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x40a68d; continue; }
  pc = 0x40a61b; continue;
 }
 0x40a61b => {
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x40a657; continue; }
  pc = 0x40a620; continue;
 }
 0x40a620 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if !cpu.zf { pc = 0x40a63f; continue; }
  pc = 0x40a627; continue;
 }
 0x40a627 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if !cpu.zf { pc = 0x40a639; continue; }
  pc = 0x40a630; continue;
 }
 0x40a630 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x40a657; continue;
 }
 0x40a639 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x40a63f; continue;
 }
 0x40a63f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x40a657; continue;
 }
 0x40a657 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x40a68d; continue; }
  pc = 0x40a65f; continue;
 }
 0x40a65f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x40a672; continue; }
  pc = 0x40a666; continue;
 }
 0x40a666 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x40a672 => {
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x40a68d; continue;
 }
 0x40a68d => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a690); }
 let mut pc: u32 = 0x40a690;
 loop { match pc {
 0x40a690 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0efbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x40a6b0); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40a6d1; continue; }
  pc = 0x40a6c3; continue;
 }
 0x40a6c3 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40a6cf); f_00435a20(cpu);
  pc = 0x40a6d3; continue;
 }
 0x40a6d1 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40a6d3; continue;
 }
 0x40a6d3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40a6ed); f_004376d0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a700); }
 let mut pc: u32 = 0x40a700;
 loop { match pc {
 0x40a700 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x138u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a710); }
 let mut pc: u32 = 0x40a710;
 loop { match pc {
 0x40a710 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x40a722); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a750); }
 let mut pc: u32 = 0x40a750;
 loop { match pc {
 0x40a750 => {
  pc = 0x40a760; continue;
 }
 0x40a760 => {
  { let v: u32 = 0x4df810u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40a787; continue; }
  pc = 0x40a769; continue;
 }
 0x40a769 => {
  { let v = 0x500ba8u32; cpu.push(v); }
  { let v = 0x500ba4u32; cpu.push(v); }
  { let v = 0x500ba0u32; cpu.push(v); }
  { let v = 0x4df804u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40a783); f_004c2452(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40a787 => {
  { let v: u32 = 0x0u32; cpu.w32(0x500ba0u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x500ba4u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x500ba8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a7b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a7b0); }
 let mut pc: u32 = 0x40a7b0;
 loop { match pc {
 0x40a7b0 => {
  cpu.push(0x40a7b5); f_0040a7c0(cpu);
  pc = 0x40a7d0; continue;
 }
 0x40a7d0 => {
  { let v = 0x40a7e0u32; cpu.push(v); }
  cpu.push(0x40a7da); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a7c0); }
 let mut pc: u32 = 0x40a7c0;
 loop { match pc {
 0x402b80 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0901u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x402bb1); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x402bcb); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x402be6); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x64u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x64u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x2u32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40a7c0 => {
  { let v: u32 = 0x500be0u32; cpu.ecx = v; }
  pc = 0x402b80; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a7e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a7e0); }
 let mut pc: u32 = 0x40a7e0;
 loop { match pc {
 0x402c30 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d093cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x402c5c); f_00402d30(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x402c73; continue; }
  pc = 0x402c6a; continue;
 }
 0x402c6a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x402c70); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x402c73; continue;
 }
 0x402c73 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x402cb0; continue; }
  pc = 0x402c88; continue;
 }
 0x402c88 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x402cad; continue; }
  pc = 0x402c91; continue;
 }
 0x402c91 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x402cad; continue; }
  pc = 0x402c95; continue;
 }
 0x402c95 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x402ca4; continue; }
  pc = 0x402c9b; continue;
 }
 0x402c9b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x402ca1); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x402ca4; continue;
 }
 0x402ca4 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x402caa); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x402cad; continue;
 }
 0x402cad => {
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  pc = 0x402cb0; continue;
 }
 0x402cb0 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x402ce3; continue; }
  pc = 0x402cbb; continue;
 }
 0x402cbb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x402ce0; continue; }
  pc = 0x402cc4; continue;
 }
 0x402cc4 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x402ce0; continue; }
  pc = 0x402cc8; continue;
 }
 0x402cc8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x402cd7; continue; }
  pc = 0x402cce; continue;
 }
 0x402cce => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x402cd4); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x402cd7; continue;
 }
 0x402cd7 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x402cdd); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x402ce0; continue;
 }
 0x402ce0 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x402ce3; continue;
 }
 0x402ce3 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x402d1a; continue; }
  pc = 0x402cf2; continue;
 }
 0x402cf2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x402d17; continue; }
  pc = 0x402cfb; continue;
 }
 0x402cfb => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x402d17; continue; }
  pc = 0x402cff; continue;
 }
 0x402cff => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x402d0e; continue; }
  pc = 0x402d05; continue;
 }
 0x402d05 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x402d0b); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x402d0e; continue;
 }
 0x402d0e => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x402d14); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x402d17; continue;
 }
 0x402d17 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x402d1a; continue;
 }
 0x402d1a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40a7e0 => {
  { let v: u32 = 0x500be0u32; cpu.ecx = v; }
  pc = 0x402c30; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a7f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a7f0); }
 let mut pc: u32 = 0x40a7f0;
 loop { match pc {
 0x40a7f0 => {
  cpu.push(0x40a7f5); f_0040a800(cpu);
  pc = 0x40a810; continue;
 }
 0x40a810 => {
  { let v = 0x40a820u32; cpu.push(v); }
  cpu.push(0x40a81a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a800); }
 let mut pc: u32 = 0x40a800;
 loop { match pc {
 0x40a800 => {
  { let v: u32 = 0x500c28u32; cpu.ecx = v; }
  f_0040f680(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a820); }
 let mut pc: u32 = 0x40a820;
 loop { match pc {
 0x40a820 => {
  { let v: u32 = 0x500c28u32; cpu.ecx = v; }
  f_0040f840(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a830); }
 let mut pc: u32 = 0x40a830;
 loop { match pc {
 0x40a830 => {
  cpu.push(0x40a835); f_0040a840(cpu);
  pc = 0x40a870; continue;
 }
 0x40a870 => {
  { let v = 0x40a880u32; cpu.push(v); }
  cpu.push(0x40a87a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a840); }
 let mut pc: u32 = 0x40a840;
 loop { match pc {
 0x40a840 => {
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x40a8a0u32; cpu.push(v); }
  { let v = 0x4df7c0u32; cpu.push(v); }
  { let v = 0x4df1c8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4df818u32; cpu.push(v); }
  { let v: u32 = 0x500bb0u32; cpu.ecx = v; }
  cpu.push(0x40a862); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a880); }
 let mut pc: u32 = 0x40a880;
 loop { match pc {
 0x40a880 => {
  { let v: u8 = cpu.r8(0x500b98u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40a89e; continue; }
  pc = 0x40a88c; continue;
 }
 0x40a88c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x500b98u32, v); }
  { let v: u32 = 0x500bb0u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x40a89e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4243d0 => {
  { let v: u32 = cpu.r32(0x504248u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x4243dc; continue;
 }
 0x4243dc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x424401; continue;
 }
 0x424401 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x424413; continue; }
  pc = 0x424406; continue;
 }
 0x424406 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  pc = 0x424413; continue;
 }
 0x424413 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x424401; continue; }
  pc = 0x42441a; continue;
 }
 0x42441a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x424431; continue; }
  pc = 0x424421; continue;
 }
 0x424421 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x424427); f_004c2085(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x424431; continue;
 }
 0x424431 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a8a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a8a0); }
 let mut pc: u32 = 0x40a8a0;
 loop { match pc {
 0x40a8a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0f1bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x40a8be); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40a8e0; continue; }
  pc = 0x40a8d1; continue;
 }
 0x40a8d1 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x40a8d8); f_004247f0(cpu);
  { let v: u32 = 0x4d53f0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x40a8e0; continue;
 }
 0x40a8e0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a8f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a8f0); }
 let mut pc: u32 = 0x40a8f0;
 loop { match pc {
 0x40a8f0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x40a8f8); f_00407b30(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x40a908; continue; }
  pc = 0x40a8ff; continue;
 }
 0x40a8ff => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40a905); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x40a908; continue;
 }
 0x40a908 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a910); }
 let mut pc: u32 = 0x40a910;
 loop { match pc {
 0x40a910 => {
  { let v: u32 = 0x500bb0u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a920); }
 let mut pc: u32 = 0x40a920;
 loop { match pc {
 0x40a920 => {
  cpu.push(0x40a925); f_0040ac50(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a930); }
 let mut pc: u32 = 0x40a930;
 loop { match pc {
 0x40a930 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40a955; continue; }
  pc = 0x40a93a; continue;
 }
 0x40a93a => {
  { let v: u8 = cpu.r8(0x154u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x40a955; continue; }
  pc = 0x40a944; continue;
 }
 0x40a944 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x40a94b); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x501170u32, v); }
  pc = 0x40a955; continue;
 }
 0x40a955 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a960); }
 let mut pc: u32 = 0x40a960;
 loop { match pc {
 0x40a960 => {
  cpu.push(0x40a965); f_0040a970(cpu);
  pc = 0x40a9a0; continue;
 }
 0x40a9a0 => {
  { let v = 0x40a9b0u32; cpu.push(v); }
  cpu.push(0x40a9aa); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a970); }
 let mut pc: u32 = 0x40a970;
 loop { match pc {
 0x40a970 => {
  { let v: u32 = 0x500d38u32; cpu.ecx = v; }
  pc = 0x40a980; continue;
 }
 0x40a980 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x40a988); f_004247f0(cpu);
  { let v: u32 = 0x4d53f0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a9b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a9b0); }
 let mut pc: u32 = 0x40a9b0;
 loop { match pc {
 0x40a9b0 => {
  { let v: u32 = 0x500d38u32; cpu.ecx = v; }
  f_00407b30(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a9c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a9c0); }
 let mut pc: u32 = 0x40a9c0;
 loop { match pc {
 0x40a9c0 => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  pc = 0x4a2c00; continue;
 }
 0x4a2c00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x4a2c3a; continue; }
  pc = 0x4a2c11; continue;
 }
 0x4a2c11 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4a2c1a; continue; }
  pc = 0x4a2c15; continue;
 }
 0x4a2c15 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4a2c29; continue; }
  pc = 0x4a2c1a; continue;
 }
 0x4a2c1a => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4a2c26); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4a2c29; continue;
 }
 0x4a2c29 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  cpu.push(0x4a2c35); f_004a42b0(cpu);
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4a2c11; continue; }
  pc = 0x4a2c3a; continue;
 }
 0x4a2c3a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040a9d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40a9d0); }
 let mut pc: u32 = 0x40a9d0;
 loop { match pc {
 0x40a9d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x501174u32); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x7u8); }
  if !cpu.zf { pc = 0x40a9f0; continue; }
  pc = 0x40a9e3; continue;
 }
 0x40a9e3 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x40ab2f; continue; }
  pc = 0x40a9f0; continue;
 }
 0x40a9f0 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x40aaa3; continue; }
  pc = 0x40a9fe; continue;
 }
 0x40a9fe => {
  { let v: u32 = cpu.r32(0x501198u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x40aa3c; continue; }
  pc = 0x40aa08; continue;
 }
 0x40aa08 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x40aa0f); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40aa32; continue; }
  pc = 0x40aa18; continue;
 }
 0x40aa18 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x40aa29); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x40aa34; continue;
 }
 0x40aa32 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x40aa34; continue;
 }
 0x40aa34 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x501198u32, v); }
  pc = 0x40aa3c; continue;
 }
 0x40aa3c => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edx; cpu.ebp = v; }
  if cpu.zf { pc = 0x40ab35; continue; }
  pc = 0x40aa46; continue;
 }
 0x40aa46 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40aa51; continue; }
  pc = 0x40aa4c; continue;
 }
 0x40aa4c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x40aa53; continue;
 }
 0x40aa51 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x40aa53; continue;
 }
 0x40aa53 => {
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40aa6c); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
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
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40aaa3 => {
  { let v: u32 = cpu.r32(0x501198u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40ab15; continue; }
  pc = 0x40aaac; continue;
 }
 0x40aaac => {
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40aac5; continue; }
  pc = 0x40aab6; continue;
 }
 0x40aab6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40aac0); f_004a5b20(cpu);
  { let v: u32 = cpu.r32(0x501198u32); cpu.eax = v; }
  pc = 0x40aac5; continue;
 }
 0x40aac5 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if cpu.zf { pc = 0x40ab05; continue; }
  pc = 0x40aacb; continue;
 }
 0x40aacb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40aafc; continue; }
  pc = 0x40aad1; continue;
 }
 0x40aad1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x40aaf6; continue; }
  pc = 0x40aada; continue;
 }
 0x40aada => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40aaf6; continue; }
  pc = 0x40aade; continue;
 }
 0x40aade => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40aaed; continue; }
  pc = 0x40aae4; continue;
 }
 0x40aae4 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40aaea); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40aaed; continue;
 }
 0x40aaed => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40aaf3); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40aaf6; continue;
 }
 0x40aaf6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x40aafc; continue;
 }
 0x40aafc => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x40ab02); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40ab05; continue;
 }
 0x40ab05 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x501198u32, v); }
  pc = 0x40ab15; continue;
 }
 0x40ab15 => {
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40ab25; continue; }
  pc = 0x40ab1f; continue;
 }
 0x40ab1f => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40ab25); f_004a5b20(cpu);
  pc = 0x40ab25; continue;
 }
 0x40ab25 => {
  { let v: u32 = cpu.r32(0x501174u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40ab35; continue; }
  pc = 0x40ab2f; continue;
 }
 0x40ab2f => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40ab35); f_00416720(cpu);
  pc = 0x40ab35; continue;
 }
 0x40ab35 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ab40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ab40); }
 let mut pc: u32 = 0x40ab40;
 loop { match pc {
 0x40ab40 => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40ab4a); f_004a2c40(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn o_0040ab60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ab60); }
 let mut pc: u32 = 0x40ab60;
 loop { match pc {
 0x40ab60 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40ab6d); f_004a2c40(cpu);
  { let v = 0x4df838u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x40ab79); f_0042ed60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x40ab81); f_004c22b8(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x40abab; continue; }
  pc = 0x40ab8b; continue;
 }
 0x40ab8b => {
  cpu.push(0x40ab90); f_0040ad60(cpu);
  cpu.push(0x40ab95); f_0041da00(cpu);
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x4df828u32; cpu.push(v); }
  cpu.push(0x40aba4); f_0042f2c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40abab => {
  cpu.push(0x40abb0); f_0041d9b0(cpu);
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  cpu.push(0x40abbb); f_0049f370(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x40abc9; continue; }
  pc = 0x40abbf; continue;
 }
 0x40abbf => {
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40abc9); f_00498cd0(cpu);
  pc = 0x40abc9; continue;
 }
 0x40abc9 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x40abd0); f_004a40d0(cpu);
  { let v: u32 = cpu.r32(0x500c10u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x40ac10; continue; }
  pc = 0x40abdb; continue;
 }
 0x40abdb => {
  { let v = 0x800u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4df4d4u32; cpu.push(v); }
  cpu.push(0x40abeb); f_0043d610(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df828u32; cpu.push(v); }
  cpu.push(0x40abf9); f_0042ee00(cpu);
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x4df828u32; cpu.push(v); }
  cpu.push(0x40ac0d); f_0042f2c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x40ac10; continue;
 }
 0x40ac10 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ac50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ac50); }
 let mut pc: u32 = 0x40ac50;
 loop { match pc {
 0x40ac50 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40ac70; continue; }
  pc = 0x40ac5a; continue;
 }
 0x40ac5a => {
  cpu.push(0x40ac5f); f_0049e7d0(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x40ac70; continue; }
  pc = 0x40ac63; continue;
 }
 0x40ac63 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40ac70); f_0049e7a0(cpu);
  pc = 0x40ac70; continue;
 }
 0x40ac70 => {
  f_0040ab60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ac80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ac80); }
 let mut pc: u32 = 0x40ac80;
 loop { match pc {
 0x40ac20 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40ac46; continue; }
  pc = 0x40ac2a; continue;
 }
 0x40ac2a => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40ac31); f_0049e7a0(cpu);
  { let v: u32 = cpu.r32(0x501170u32); cpu.eax = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40ac41); f_00498c10(cpu);
  f_0041d9b0(cpu); return;
 }
 0x40ac46 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40ac80 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40ac9d; continue; }
  pc = 0x40ac8a; continue;
 }
 0x40ac8a => {
  cpu.push(0x40ac8f); f_004a0060(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40ac98; continue; }
  pc = 0x40ac93; continue;
 }
 0x40ac93 => {
  f_0040ac50(cpu); return;
 }
 0x40ac98 => {
  pc = 0x40ac20; continue;
 }
 0x40ac9d => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040aca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40aca0); }
 let mut pc: u32 = 0x40aca0;
 loop { match pc {
 0x40aca0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40acb4); f_00497f30(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040acc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40acc0); }
 let mut pc: u32 = 0x40acc0;
 loop { match pc {
 0x40acc0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40accf); f_00497f10(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040acd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40acd0); }
 let mut pc: u32 = 0x40acd0;
 loop { match pc {
 0x40acd0 => {
  { let v = (cpu.r32(0xb1286cu32) as i32 as f64); cpu.fpush(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb1286cu32); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0xb12868u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb12868u32); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc9878cu32); cpu.push(0x40ad09); cpu.call(t);
  { let v: u32 = cpu.r32(0xb1286cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb12868u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc987b0u32); cpu.push(0x40ad20); cpu.call(t);
  { let v = 0x4eb3b8u32; cpu.push(v); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x40ad2b); cpu.call(t);
  { let v = (cpu.r32(0xb1286cu32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0x38u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0xb12868u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc987a4u32); cpu.push(0x40ad4b); cpu.call(t);
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x40ad53); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ad60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ad60); }
 let mut pc: u32 = 0x40ad60;
 loop { match pc {
 0x40ad60 => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40ad81; continue; }
  pc = 0x40ad6a; continue;
 }
 0x40ad6a => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40ad71); f_0049e7a0(cpu);
  { let v: u32 = cpu.r32(0x501178u32); cpu.eax = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40ad81); f_00498c10(cpu);
  pc = 0x40ad81; continue;
 }
 0x40ad81 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ad90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ad90); }
 let mut pc: u32 = 0x40ad90;
 loop { match pc {
 0x40ad90 => {
  { let v: u32 = cpu.r32(0x501150u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x34u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40af41; continue; }
  pc = 0x40ada0; continue;
 }
 0x40ada0 => {
  { let v: u32 = cpu.r32(0x501168u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40af41; continue; }
  pc = 0x40adad; continue;
 }
 0x40adad => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40af41; continue; }
  pc = 0x40adb8; continue;
 }
 0x40adb8 => {
  { let v = cpu.rf32(0x501158u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x40ae43; continue; }
  pc = 0x40adeb; continue;
 }
 0x40adeb => {
  { let v = (cpu.r32(0xb06208u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x50115cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x501158u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x40ae14; continue; }
  pc = 0x40ae0a; continue;
 }
 0x40ae0a => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  pc = 0x40ae29; continue;
 }
 0x40ae14 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x4d53e8u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x40ae29; continue; }
  pc = 0x40ae21; continue;
 }
 0x40ae21 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4d53e8u32); cpu.fpush(v); }
  pc = 0x40ae29; continue;
 }
 0x40ae29 => {
  { let v = cpu.rf32(0x501164u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x501160u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x501160u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x40ae43; continue;
 }
 0x40ae43 => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40ae53); f_0049eb00(cpu);
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x40ae6c); f_0049eb00(cpu);
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x501154u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x40ae95; continue; }
  pc = 0x40ae89; continue;
 }
 0x40ae89 => {
  { let v: u32 = cpu.r32(0x501154u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x40ae9d; continue;
 }
 0x40ae95 => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x40ae9d; continue;
 }
 0x40ae9d => {
  { let v: u32 = cpu.r32(0x501168u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xc98800u32); cpu.push(0x40aeac); cpu.call(t);
  { let v: u32 = cpu.r32(0x501168u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xc98804u32); cpu.push(0x40aecc); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x40aee7); cpu.call(t);
  { let v: u32 = cpu.r32(0x501168u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0) - cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53dcu32); cpu.set_st(0, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d53dcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xc98790u32); cpu.push(0x40af36); cpu.call(t);
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xc98788u32); cpu.push(0x40af3e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  pc = 0x40af41; continue;
 }
 0x40af41 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x34u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040b5f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40b5f0); }
 let mut pc: u32 = 0x40b5f0;
 loop { match pc {
 0x40b5f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0f38u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40b61a); f_004a2c40(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b675; continue; }
  pc = 0x40b622; continue;
 }
 0x40b622 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x40b629; continue;
 }
 0x40b629 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x40b651; continue; }
  pc = 0x40b633; continue;
 }
 0x40b633 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40b64d; continue; }
  pc = 0x40b637; continue;
 }
 0x40b637 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x40b651; continue; }
  pc = 0x40b643; continue;
 }
 0x40b643 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40b629; continue; }
  pc = 0x40b64d; continue;
 }
 0x40b64d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40b656; continue;
 }
 0x40b651 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x40b656; continue;
 }
 0x40b656 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = 0x0u32; cpu.push(v); }
  if !cpu.zf { pc = 0x40b663; continue; }
  pc = 0x40b65c; continue;
 }
 0x40b65c => {
  cpu.push(0x40b661); f_0040c100(cpu);
  pc = 0x40b67d; continue;
 }
 0x40b663 => {
  cpu.push(0x40b668); f_0040c100(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b670); f_0040b7c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40b680; continue;
 }
 0x40b675 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b67d); f_0040b7c0(cpu);
  pc = 0x40b67d; continue;
 }
 0x40b67d => {
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40b680; continue;
 }
 0x40b680 => {
  cpu.push(0x40b685); f_0040ab60(cpu);
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40b6b2; continue; }
  pc = 0x40b691; continue;
 }
 0x40b691 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x40b6b2; continue; }
  pc = 0x40b69a; continue;
 }
 0x40b69a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b6a9; continue; }
  pc = 0x40b6a0; continue;
 }
 0x40b6a0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b6a6); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40b6a9; continue;
 }
 0x40b6a9 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40b6af); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40b6b2; continue;
 }
 0x40b6b2 => {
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
pub fn f_0040b6d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40b6d0); }
 let mut pc: u32 = 0x40b6d0;
 loop { match pc {
 0x40b6d0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40b6da); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x40b6f2; continue; }
  pc = 0x40b6df; continue;
 }
 0x40b6df => {
  { let v = 0x4df840u32; cpu.push(v); }
  cpu.push(0x40b6e9); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40b6f2 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40b6f9); f_0042cb60(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.esp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x40b75a; continue; }
  pc = 0x40b70b; continue;
 }
 0x40b70b => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b726); f_00441d00(cpu);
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x40b751); f_0040b5f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40b75a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40b765); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x40b77a); f_0040b5f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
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
pub fn f_0040b790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40b790); }
 let mut pc: u32 = 0x40b790;
 loop { match pc {
 0x40b790 => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40b79a); f_004a2c40(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40b7ad; continue; }
  pc = 0x40b79e; continue;
 }
 0x40b79e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b7ad); f_004a3420(cpu);
  pc = 0x40b7ad; continue;
 }
 0x40b7ad => {
  f_0040ab60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040b7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40b7c0); }
 let mut pc: u32 = 0x40b7c0;
 loop { match pc {
 0x40b7c0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40b7cf); f_004a2c40(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x40b8c2; continue; }
  pc = 0x40b7db; continue;
 }
 0x40b7db => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x40b832; continue; }
  pc = 0x40b7e7; continue;
 }
 0x40b7e7 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b804); f_00441d00(cpu);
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
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40b84f; continue;
 }
 0x40b832 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40b83f); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40b84f; continue;
 }
 0x40b84f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x40b85b; continue;
 }
 0x40b85b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x40b883; continue; }
  pc = 0x40b865; continue;
 }
 0x40b865 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40b87f; continue; }
  pc = 0x40b869; continue;
 }
 0x40b869 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x40b883; continue; }
  pc = 0x40b875; continue;
 }
 0x40b875 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40b85b; continue; }
  pc = 0x40b87f; continue;
 }
 0x40b87f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40b888; continue;
 }
 0x40b883 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x40b888; continue;
 }
 0x40b888 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if cpu.zf { pc = 0x40b8be; continue; }
  pc = 0x40b891; continue;
 }
 0x40b891 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x40b8be; continue; }
  pc = 0x40b8a2; continue;
 }
 0x40b8a2 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x40b8be; continue; }
  pc = 0x40b8a6; continue;
 }
 0x40b8a6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x40b8b5; continue; }
  pc = 0x40b8ac; continue;
 }
 0x40b8ac => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b8b2); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40b8b5; continue;
 }
 0x40b8b5 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40b8bb); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40b8be; continue;
 }
 0x40b8be => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x40b93e; continue; }
  pc = 0x40b8c2; continue;
 }
 0x40b8c2 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.esp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x40b91b; continue; }
  pc = 0x40b8d4; continue;
 }
 0x40b8d4 => {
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
  cpu.push(0x40b8ef); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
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
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40b934; continue;
 }
 0x40b91b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40b926); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40b934; continue;
 }
 0x40b934 => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40b93e); f_004a3020(cpu);
  pc = 0x40b93e; continue;
 }
 0x40b93e => {
  cpu.push(0x40b943); f_0040ab60(cpu);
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
pub fn f_0040b950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40b950); }
 let mut pc: u32 = 0x40b950;
 loop { match pc {
 0x40b950 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40b95f); f_004a2c40(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x40ba52; continue; }
  pc = 0x40b96b; continue;
 }
 0x40b96b => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x40b9c2; continue; }
  pc = 0x40b977; continue;
 }
 0x40b977 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40b994); f_00441d00(cpu);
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
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40b9df; continue;
 }
 0x40b9c2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40b9cf); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40b9df; continue;
 }
 0x40b9df => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x40b9eb; continue;
 }
 0x40b9eb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x40ba13; continue; }
  pc = 0x40b9f5; continue;
 }
 0x40b9f5 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40ba0f; continue; }
  pc = 0x40b9f9; continue;
 }
 0x40b9f9 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x40ba13; continue; }
  pc = 0x40ba05; continue;
 }
 0x40ba05 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40b9eb; continue; }
  pc = 0x40ba0f; continue;
 }
 0x40ba0f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40ba18; continue;
 }
 0x40ba13 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x40ba18; continue;
 }
 0x40ba18 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if cpu.zf { pc = 0x40ba4e; continue; }
  pc = 0x40ba21; continue;
 }
 0x40ba21 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x40ba4e; continue; }
  pc = 0x40ba32; continue;
 }
 0x40ba32 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x40ba4e; continue; }
  pc = 0x40ba36; continue;
 }
 0x40ba36 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x40ba45; continue; }
  pc = 0x40ba3c; continue;
 }
 0x40ba3c => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40ba42); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40ba45; continue;
 }
 0x40ba45 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40ba4b); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40ba4e; continue;
 }
 0x40ba4e => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x40bace; continue; }
  pc = 0x40ba52; continue;
 }
 0x40ba52 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.esp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x40baab; continue; }
  pc = 0x40ba64; continue;
 }
 0x40ba64 => {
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
  cpu.push(0x40ba7f); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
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
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40bac4; continue;
 }
 0x40baab => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40bab6); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40bac4; continue;
 }
 0x40bac4 => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40bace); f_004a2e90(cpu);
  pc = 0x40bace; continue;
 }
 0x40bace => {
  cpu.push(0x40bad3); f_0040ab60(cpu);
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
pub fn f_0040bae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40bae0); }
 let mut pc: u32 = 0x40bae0;
 loop { match pc {
 0x40bae0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x40bb3d; continue; }
  pc = 0x40bafa; continue;
 }
 0x40bafa => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40bb15); f_00441d00(cpu);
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
  pc = 0x40bb58; continue;
 }
 0x40bb3d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40bb48); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40bb58; continue;
 }
 0x40bb58 => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40bb62); f_004a3260(cpu);
  cpu.push(0x40bb67); f_0040ab60(cpu);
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
pub fn f_0040bb70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40bb70); }
 let mut pc: u32 = 0x40bb70;
 loop { match pc {
 0x40bb70 => {
  cpu.push(0x40bb75); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x40bb88; continue; }
  pc = 0x40bb7a; continue;
 }
 0x40bb7a => {
  { let v = 0x4df860u32; cpu.push(v); }
  cpu.push(0x40bb84); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40bb88 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40bb8f); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40bb95); f_0040b7c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040bba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40bba0); }
 let mut pc: u32 = 0x40bba0;
 loop { match pc {
 0x40bba0 => {
  cpu.push(0x40bba5); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x40bbb8; continue; }
  pc = 0x40bbaa; continue;
 }
 0x40bbaa => {
  { let v = 0x4df87cu32; cpu.push(v); }
  cpu.push(0x40bbb4); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40bbb8 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40bbbf); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40bbc5); f_0040b950(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040bbd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40bbd0); }
 let mut pc: u32 = 0x40bbd0;
 loop { match pc {
 0x40bbd0 => {
  cpu.push(0x40bbd5); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x40bbe7; continue; }
  pc = 0x40bbda; continue;
 }
 0x40bbda => {
  { let v = 0x4df89cu32; cpu.push(v); }
  cpu.push(0x40bbe4); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40bbe7; continue;
 }
 0x40bbe7 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40bbee); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40bbf4); f_004c2511(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40bbfa); f_0040b790(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040bc00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40bc00); }
 let mut pc: u32 = 0x40bc00;
 loop { match pc {
 0x40bc00 => {
  cpu.push(0x40bc05); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x40bc18; continue; }
  pc = 0x40bc0a; continue;
 }
 0x40bc0a => {
  { let v = 0x4df900u32; cpu.push(v); }
  cpu.push(0x40bc14); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40bc18 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40bc1f); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40bc25); f_0040bae0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040bc30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40bc30); }
 let mut pc: u32 = 0x40bc30;
 loop { match pc {
 0x40bc30 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0f7eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40bc5f); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40bc7c); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x48u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40bc8e); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x40bd24; continue; }
  pc = 0x40bc97; continue;
 }
 0x40bc97 => {
  { let v = 0x4df91cu32; cpu.push(v); }
  cpu.push(0x40bca1); f_0042d110(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40bcd9; continue; }
  pc = 0x40bcb0; continue;
 }
 0x40bcb0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x40bcd5; continue; }
  pc = 0x40bcc1; continue;
 }
 0x40bcc1 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x40bcd5; continue; }
  pc = 0x40bcc5; continue;
 }
 0x40bcc5 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x40bccc); f_004053b0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40bcd2); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40bcd5; continue;
 }
 0x40bcd5 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x40bcd9; continue;
 }
 0x40bcd9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40bf55; continue; }
  pc = 0x40bced; continue;
 }
 0x40bced => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x40bf55; continue; }
  pc = 0x40bd02; continue;
 }
 0x40bd02 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x40bf55; continue; }
  pc = 0x40bd0a; continue;
 }
 0x40bd0a => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40bd11); f_00405520(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x3cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40bd24 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40bd2b); f_0042cb60(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x40bd55; continue; }
  pc = 0x40bd34; continue;
 }
 0x40bd34 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40bd40); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x40be3f; continue;
 }
 0x40bd55 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x40bda8; continue; }
  pc = 0x40bd5d; continue;
 }
 0x40bd5d => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40bd79); f_00441d00(cpu);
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
  pc = 0x40be3f; continue;
 }
 0x40bda8 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x40be3f; continue; }
  pc = 0x40bdb0; continue;
 }
 0x40bdb0 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40bdb9); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x40bdf9; continue; }
  pc = 0x40bdc3; continue;
 }
 0x40bdc3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x40bdf9; continue; }
  pc = 0x40bdcc; continue;
 }
 0x40bdcc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40bdea; continue; }
  pc = 0x40bdd8; continue;
 }
 0x40bdd8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40bdd8; continue; }
  pc = 0x40bdea; continue;
 }
 0x40bdea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x40be3f; continue;
 }
 0x40bdf9 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  cpu.push(0x40be15); f_00441d00(cpu);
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
  pc = 0x40be3f; continue;
 }
 0x40be3f => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x40be46); f_004341e0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u8 = 0x2u8; cpu.w8(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40be6e; continue; }
  pc = 0x40be58; continue;
 }
 0x40be58 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x40be5f); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40be6a); f_004364c0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x40be70; continue;
 }
 0x40be6e => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x40be70; continue;
 }
 0x40be70 => {
  { let v: u8 = 0x1u8; cpu.w8(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3u32; cpu.ebp = v; }
  cpu.push(0x40be7f); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40bf0e; continue; }
  pc = 0x40be87; continue;
 }
 0x40be87 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x40be8d); f_0042cb60(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40bed4; continue; }
  pc = 0x40be99; continue;
 }
 0x40be99 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x40bea0); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u8 = 0x3u8; cpu.w8(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40bec3; continue; }
  pc = 0x40beb2; continue;
 }
 0x40beb2 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x40bebf); f_00407a80(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x40bec5; continue;
 }
 0x40bec3 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x40bec5; continue;
 }
 0x40bec5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x40bed4); f_00407450(cpu);
  pc = 0x40bed4; continue;
 }
 0x40bed4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40bede); f_004332a0(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x48u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  cpu.push(0x40bef0); f_004077c0(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x48u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40befe); f_00407ab0(cpu);
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  cpu.push(0x40bf04); f_0042cb50(cpu);
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x40be87; continue; }
  pc = 0x40bf0c; continue;
 }
 0x40bf0c => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x40bf0e; continue;
 }
 0x40bf0e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x40bf20); f_00405cc0(cpu);
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40bf2a); f_004a2c60(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x40bf40; continue; }
  pc = 0x40bf37; continue;
 }
 0x40bf37 => {
  cpu.push(0x40bf3c); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x40bf40; continue;
 }
 0x40bf40 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x40bf55; continue; }
  pc = 0x40bf50; continue;
 }
 0x40bf50 => {
  cpu.push(0x40bf55); f_004053c0(cpu);
  pc = 0x40bf55; continue;
 }
 0x40bf55 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x3cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040bf70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40bf70); }
 let mut pc: u32 = 0x40bf70;
 loop { match pc {
 0x40bf70 => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  pc = 0x4a2bb0; continue;
 }
 0x4a2bb0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x4a2bf9; continue; }
  pc = 0x4a2bc1; continue;
 }
 0x4a2bc1 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4a2bca; continue; }
  pc = 0x4a2bc5; continue;
 }
 0x4a2bc5 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4a2bd9; continue; }
  pc = 0x4a2bca; continue;
 }
 0x4a2bca => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4a2bd6); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4a2bd9; continue;
 }
 0x4a2bd9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df79cu32; cpu.push(v); }
  let t = cpu.r32(0x9b2200u32); cpu.push(0x4a2bf1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4a2bc1; continue; }
  pc = 0x4a2bf9; continue;
 }
 0x4a2bf9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040bf80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40bf80); }
 let mut pc: u32 = 0x40bf80;
 loop { match pc {
 0x40bf80 => {
  { let v: u32 = cpu.r32(0x9b1000u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040bf90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40bf90); }
 let mut pc: u32 = 0x40bf90;
 loop { match pc {
 0x40bf90 => {
  { let v: u32 = cpu.r32(0x9b1000u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40bfac; continue; }
  pc = 0x40bf9c; continue;
 }
 0x40bf9c => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1bu32; cpu.push(v); }
  cpu.push(0x40bfa5); f_0040aca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40bfac => {
  { let v: u32 = cpu.r32(0x501190u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40c0ee; continue; }
  pc = 0x40bfb9; continue;
 }
 0x40bfb9 => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40bfc3); f_004a2c40(cpu);
  { let v: u32 = cpu.r32(0x50117cu32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.r32(0xb06160u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x40bfdb; continue; }
  pc = 0x40bfd2; continue;
 }
 0x40bfd2 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x40c0ee; continue; }
  pc = 0x40bfdb; continue;
 }
 0x40bfdb => {
  { let v: u32 = cpu.r32(0x501190u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40bff7; continue; }
  pc = 0x40bfe5; continue;
 }
 0x40bfe5 => {
  { cpu.sub32(cpu.eax, 0x6u32); }
  if cpu.zf { pc = 0x40c0ee; continue; }
  pc = 0x40bfee; continue;
 }
 0x40bfee => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if cpu.zf { pc = 0x40c0ee; continue; }
  pc = 0x40bff7; continue;
 }
 0x40bff7 => {
  cpu.push(0x40bffc); f_00408470(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40c0ee; continue; }
  pc = 0x40c004; continue;
 }
 0x40c004 => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40c00e); f_004a2c40(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c024; continue; }
  pc = 0x40c016; continue;
 }
 0x40c016 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40c022); f_004a3420(cpu);
  pc = 0x40c02d; continue;
 }
 0x40c024 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40c02a); f_0040b7c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40c02d; continue;
 }
 0x40c02d => {
  cpu.push(0x40c032); f_0040ab60(cpu);
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40c03c); f_004a2c40(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c0ee; continue; }
  pc = 0x40c044; continue;
 }
 0x40c044 => {
  { let v: u32 = 0x4df7fcu32; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x40c04b; continue;
 }
 0x40c04b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x40c073; continue; }
  pc = 0x40c055; continue;
 }
 0x40c055 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40c06f; continue; }
  pc = 0x40c059; continue;
 }
 0x40c059 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x40c073; continue; }
  pc = 0x40c065; continue;
 }
 0x40c065 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40c04b; continue; }
  pc = 0x40c06f; continue;
 }
 0x40c06f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40c078; continue;
 }
 0x40c073 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x40c078; continue;
 }
 0x40c078 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40c0ee; continue; }
  pc = 0x40c07c; continue;
 }
 0x40c07c => {
  { let v: u32 = cpu.r32(0xb06160u32); cpu.eax = v; }
  { let v = 0x50u32; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (cpu.sf == cpu.of) { pc = 0x40c0b6; continue; }
  pc = 0x40c088; continue;
 }
 0x40c088 => {
  cpu.push(0x40c08d); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c0aa; continue; }
  pc = 0x40c094; continue;
 }
 0x40c094 => {
  { let v = 0x9b1d08u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40c0a0); f_00435a20(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x40c0da; continue;
 }
 0x40c0aa => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x40c0da; continue;
 }
 0x40c0b6 => {
  cpu.push(0x40c0bb); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c0d0; continue; }
  pc = 0x40c0c2; continue;
 }
 0x40c0c2 => {
  { let v = 0x9b1968u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40c0ce); f_00435a20(cpu);
  pc = 0x40c0d2; continue;
 }
 0x40c0d0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x40c0d2; continue;
 }
 0x40c0d2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x40c0da; continue;
 }
 0x40c0da => {
  { let v = 0x4df94cu32; cpu.push(v); }
  cpu.push(0x40c0e4); f_00405840(cpu);
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40c0ee); f_004a2c60(cpu);
  pc = 0x40c0ee; continue;
 }
 0x40c0ee => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040c100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40c100); }
 let mut pc: u32 = 0x40c100;
 loop { match pc {
 0x40c100 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40c10f); f_004a29f0(cpu);
  f_0040ab60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040c120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40c120); }
 let mut pc: u32 = 0x40c120;
 loop { match pc {
 0x40c120 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0fa3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x4df96cu32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40c197; continue; }
  pc = 0x40c14b; continue;
 }
 0x40c14b => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40c168); f_00441d00(cpu);
  { let v: u32 = 0x4df96cu32; cpu.edi = v; }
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
  pc = 0x40c1b4; continue;
 }
 0x40c197 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40c1a4); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40c1b4; continue;
 }
 0x40c1b4 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40c1bd); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x40c2db; continue; }
  pc = 0x40c1c6; continue;
 }
 0x40c1c6 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40c1cd); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x4df968u32; cpu.esi = v; }
  pc = 0x40c1d7; continue;
 }
 0x40c1d7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x40c1fb; continue; }
  pc = 0x40c1df; continue;
 }
 0x40c1df => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40c1f7; continue; }
  pc = 0x40c1e3; continue;
 }
 0x40c1e3 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x40c1fb; continue; }
  pc = 0x40c1ed; continue;
 }
 0x40c1ed => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40c1d7; continue; }
  pc = 0x40c1f7; continue;
 }
 0x40c1f7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40c200; continue;
 }
 0x40c1fb => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x40c200; continue;
 }
 0x40c200 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c2db; continue; }
  pc = 0x40c208; continue;
 }
 0x40c208 => {
  { let v: u32 = 0x4df964u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c277; continue; }
  pc = 0x40c211; continue;
 }
 0x40c211 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c21e; continue; }
  pc = 0x40c219; continue;
 }
 0x40c219 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x40c220; continue;
 }
 0x40c21e => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x40c220; continue;
 }
 0x40c220 => {
  { let v: u32 = 0x4df964u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40c240); f_00441d00(cpu);
  { let v: u32 = 0x4df964u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40c277; continue;
 }
 0x40c277 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40c2db; continue; }
  pc = 0x40c27b; continue;
 }
 0x40c27b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c288; continue; }
  pc = 0x40c283; continue;
 }
 0x40c283 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x40c28a; continue;
 }
 0x40c288 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x40c28a; continue;
 }
 0x40c28a => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x40c2a7); f_00441d00(cpu);
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40c2db; continue;
 }
 0x40c2db => {
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x40c2e2); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u8 = 0x1u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40c305; continue; }
  pc = 0x40c2f4; continue;
 }
 0x40c2f4 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x40c2fb); f_00412990(cpu);
  { let v: u32 = 0x4d53f8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x40c307; continue;
 }
 0x40c305 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x40c307; continue;
 }
 0x40c307 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x4df95cu32; cpu.push(v); }
  { let v: u8 = 0x0u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df96cu32; cpu.push(v); }
  cpu.push(0x40c322); f_00412e60(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c35f; continue; }
  pc = 0x40c332; continue;
 }
 0x40c332 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x40c35f; continue; }
  pc = 0x40c343; continue;
 }
 0x40c343 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40c35f; continue; }
  pc = 0x40c347; continue;
 }
 0x40c347 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c356; continue; }
  pc = 0x40c34d; continue;
 }
 0x40c34d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40c353); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40c356; continue;
 }
 0x40c356 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40c35c); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40c35f; continue;
 }
 0x40c35f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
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
pub fn f_0040c380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40c380); }
 let mut pc: u32 = 0x40c380;
 loop { match pc {
 0x40c380 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040c3a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40c3a0); }
 let mut pc: u32 = 0x40c3a0;
 loop { match pc {
 0x40c3a0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x40c3a8); f_0040c3c0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x40c3b8; continue; }
  pc = 0x40c3af; continue;
 }
 0x40c3af => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40c3b5); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x40c3b8; continue;
 }
 0x40c3b8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040c3c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40c3c0); }
 let mut pc: u32 = 0x40c3c0;
 loop { match pc {
 0x40c3c0 => {
  f_00412d50(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040c3d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40c3d0); }
 let mut pc: u32 = 0x40c3d0;
 loop { match pc {
 0x40c3d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0fbbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x40c3ed); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40c407; continue; }
  pc = 0x40c400; continue;
 }
 0x40c400 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40c407); f_00417060(cpu);
  pc = 0x40c407; continue;
 }
 0x40c407 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040c420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40c420); }
 let mut pc: u32 = 0x40c420;
 loop { match pc {
 0x40c420 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d0fe3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x4df97cu32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40c499; continue; }
  pc = 0x40c449; continue;
 }
 0x40c449 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40c468); f_00441d00(cpu);
  { let v: u32 = 0x4df97cu32; cpu.edi = v; }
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
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x40c4b5; continue;
 }
 0x40c499 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40c4a6); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40c4b5; continue;
 }
 0x40c4b5 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40c4c0); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40c4e3; continue; }
  pc = 0x40c4d2; continue;
 }
 0x40c4d2 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x40c4d9); f_00412990(cpu);
  { let v: u32 = 0x4d5408u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x40c4e5; continue;
 }
 0x40c4e3 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x40c4e5; continue;
 }
 0x40c4e5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x4df974u32; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df97cu32; cpu.push(v); }
  cpu.push(0x40c4ff); f_00412e60(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40c53c; continue; }
  pc = 0x40c50f; continue;
 }
 0x40c50f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x40c53c; continue; }
  pc = 0x40c520; continue;
 }
 0x40c520 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x40c53c; continue; }
  pc = 0x40c524; continue;
 }
 0x40c524 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40c533; continue; }
  pc = 0x40c52a; continue;
 }
 0x40c52a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40c530); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40c533; continue;
 }
 0x40c533 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40c539); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40c53c; continue;
 }
 0x40c53c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040c550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40c550); }
 let mut pc: u32 = 0x40c550;
 loop { match pc {
 0x40c550 => {
  cpu.push(0x40c555); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40c56c; continue; }
  pc = 0x40c55a; continue;
 }
 0x40c55a => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40c561); f_0042cb60(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40c56a); f_004a7d20(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40c56c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40c574); f_004a7d20(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040c580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40c580); }
 let mut pc: u32 = 0x40c580;
 loop { match pc {
 0x40c580 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1008u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40c5ae); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xb06160u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x40c61c; continue; }
  pc = 0x40c5c5; continue;
 }
 0x40c5c5 => {
  { let v = 0x4df9d4u32; cpu.push(v); }
  cpu.push(0x40c5cf); f_0042d110(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40c8ba; continue; }
  pc = 0x40c5e6; continue;
 }
 0x40c5e6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x40c8ba; continue; }
  pc = 0x40c5fb; continue;
 }
 0x40c5fb => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x40c8ba; continue; }
  pc = 0x40c603; continue;
 }
 0x40c603 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40c60a); f_00405520(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40c61c => {
  { let v: u32 = cpu.r32(0xb131c4u32); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x4df9ccu32; cpu.push(v); }
  { let v: u32 = 0xb14484u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40c634); f_0043dfa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.ebp, cpu.esi); }
  if !cpu.zf { pc = 0x40c65e; continue; }
  pc = 0x40c63d; continue;
 }
 0x40c63d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40c649); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x40c749; continue;
 }
 0x40c65e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x40c6b1; continue; }
  pc = 0x40c666; continue;
 }
 0x40c666 => {
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40c682); f_00441d00(cpu);
  { let v: u32 = cpu.ebp; cpu.edi = v; }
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
  pc = 0x40c749; continue;
 }
 0x40c6b1 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x40c749; continue; }
  pc = 0x40c6b9; continue;
 }
 0x40c6b9 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40c6c2); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if cpu.cf { pc = 0x40c703; continue; }
  pc = 0x40c6cc; continue;
 }
 0x40c6cc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ebp, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x40c703; continue; }
  pc = 0x40c6d5; continue;
 }
 0x40c6d5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40c6f4; continue; }
  pc = 0x40c6e2; continue;
 }
 0x40c6e2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40c6e2; continue; }
  pc = 0x40c6f4; continue;
 }
 0x40c6f4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x40c749; continue;
 }
 0x40c703 => {
  { let v: u32 = cpu.ebp; cpu.edi = v; }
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
  cpu.push(0x40c71f); f_00441d00(cpu);
  { let v: u32 = cpu.ebp; cpu.edi = v; }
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
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x40c749; continue;
 }
 0x40c749 => {
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x40c751); f_004c2530(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c78f; continue; }
  pc = 0x40c758; continue;
 }
 0x40c758 => {
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x40c760); f_004c2530(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ebp); cpu.esi = v; }
  cpu.push(0x40c770); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40c787; continue; }
  pc = 0x40c778; continue;
 }
 0x40c778 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x40c787; continue; }
  pc = 0x40c77c; continue;
 }
 0x40c77c => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x40c787; continue; }
  pc = 0x40c781; continue;
 }
 0x40c781 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x40c78c; continue;
 }
 0x40c787 => {
  { let v: u32 = 0x500a9cu32; cpu.eax = v; }
  pc = 0x40c78c; continue;
 }
 0x40c78c => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x40c78f; continue;
 }
 0x40c78f => {
  { let v: u32 = 0x500a98u32; cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40c80f; continue; }
  pc = 0x40c799; continue;
 }
 0x40c799 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x40c7a1; continue;
 }
 0x40c7a1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x40c7c9; continue; }
  pc = 0x40c7ab; continue;
 }
 0x40c7ab => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40c7c5; continue; }
  pc = 0x40c7af; continue;
 }
 0x40c7af => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x40c7c9; continue; }
  pc = 0x40c7bb; continue;
 }
 0x40c7bb => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40c7a1; continue; }
  pc = 0x40c7c5; continue;
 }
 0x40c7c5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40c7ce; continue;
 }
 0x40c7c9 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x40c7ce; continue;
 }
 0x40c7ce => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x40c80f; continue; }
  pc = 0x40c7d7; continue;
 }
 0x40c7d7 => {
  { let v = 0x4df9bcu32; cpu.push(v); }
  cpu.push(0x40c7e1); f_0042d110(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40c8ba; continue; }
  pc = 0x40c7f8; continue;
 }
 0x40c7f8 => {
  cpu.push(0x40c7fd); f_004053c0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40c80f => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df9b4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40c823); f_00407270(cpu);
  { let v = 0x4df9acu32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x38u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40c838); f_00407100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x40c854); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40c874; continue; }
  pc = 0x40c867; continue;
 }
 0x40c867 => {
  cpu.push(0x40c86c); f_004053c0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x40c874; continue;
 }
 0x40c874 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40c882); f_0049a0c0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40c88e); f_004a7d20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x40c8a9; continue; }
  pc = 0x40c895; continue;
 }
 0x40c895 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df984u32; cpu.push(v); }
  cpu.push(0x40c8a6); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40c8a9; continue;
 }
 0x40c8a9 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40c8ba); f_0049a0c0(cpu);
  pc = 0x40c8ba; continue;
 }
 0x40c8ba => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040c8d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40c8d0); }
 let mut pc: u32 = 0x40c8d0;
 loop { match pc {
 0x40c8d0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1038u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  cpu.push(0x40c8ed); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x40c90e; continue; }
  pc = 0x40c8f2; continue;
 }
 0x40c8f2 => {
  { let v = 0x4dfa34u32; cpu.push(v); }
  cpu.push(0x40c8fc); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40c90e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x4dfa28u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40c96f; continue; }
  pc = 0x40c91f; continue;
 }
 0x40c91f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40c93e); f_00441d00(cpu);
  { let v: u32 = 0x4dfa28u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x40c98b; continue;
 }
 0x40c96f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40c97c); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40c98b; continue;
 }
 0x40c98b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40c996); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40c9a6); f_00407100(cpu);
  { let v = 0x4dfa20u32; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40c9bb); f_00407100(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40c9ca); f_004a7d20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.w8(0xbu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40ca12; continue; }
  pc = 0x40c9e1; continue;
 }
 0x40c9e1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x40ca0e; continue; }
  pc = 0x40c9f2; continue;
 }
 0x40c9f2 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x40ca0e; continue; }
  pc = 0x40c9f6; continue;
 }
 0x40c9f6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40ca05; continue; }
  pc = 0x40c9fc; continue;
 }
 0x40c9fc => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40ca02); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40ca05; continue;
 }
 0x40ca05 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40ca0b); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40ca0e; continue;
 }
 0x40ca0e => {
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x40ca12; continue;
 }
 0x40ca12 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40ca4f; continue; }
  pc = 0x40ca1e; continue;
 }
 0x40ca1e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x40ca4b; continue; }
  pc = 0x40ca2f; continue;
 }
 0x40ca2f => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x40ca4b; continue; }
  pc = 0x40ca33; continue;
 }
 0x40ca33 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40ca42; continue; }
  pc = 0x40ca39; continue;
 }
 0x40ca39 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40ca3f); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40ca42; continue;
 }
 0x40ca42 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40ca48); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40ca4b; continue;
 }
 0x40ca4b => {
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x40ca4f; continue;
 }
 0x40ca4f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40ca8c; continue; }
  pc = 0x40ca5f; continue;
 }
 0x40ca5f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x40ca8c; continue; }
  pc = 0x40ca70; continue;
 }
 0x40ca70 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x40ca8c; continue; }
  pc = 0x40ca74; continue;
 }
 0x40ca74 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40ca83; continue; }
  pc = 0x40ca7a; continue;
 }
 0x40ca7a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40ca80); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40ca83; continue;
 }
 0x40ca83 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40ca89); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40ca8c; continue;
 }
 0x40ca8c => {
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x40caab; continue; }
  pc = 0x40ca96; continue;
 }
 0x40ca96 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40ca9d); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4dfa00u32; cpu.push(v); }
  cpu.push(0x40caa8); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x40caab; continue;
 }
 0x40caab => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cac0); }
 let mut pc: u32 = 0x40cac0;
 loop { match pc {
 0x40cac0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d105eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x84u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4dfa58u32; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40caf7); f_0043de20(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40cb06); f_0043d1e0(cpu);
  { let v = 0x4dfa50u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40cb1a); f_0043dc70(cpu);
  { let v = 0x18u32; cpu.push(v); }
  cpu.push(0x40cb21); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40cb43; continue; }
  pc = 0x40cb37; continue;
 }
 0x40cb37 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x40cb43); f_004aa460(cpu);
  pc = 0x40cb43; continue;
 }
 0x40cb43 => {
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40cb58); f_00498ef0(cpu);
  cpu.push(0x40cb5d); f_0040ab60(cpu);
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x90u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cb80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cb80); }
 let mut pc: u32 = 0x40cb80;
 loop { match pc {
 0x40cb80 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40cb87); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40cb8d); f_0040cac0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cba0); }
 let mut pc: u32 = 0x40cba0;
 loop { match pc {
 0x40cba0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40cbaa); f_0042ed20(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40cbc3; continue; }
  pc = 0x40cbb3; continue;
 }
 0x40cbb3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40cbbf; continue; }
  pc = 0x40cbba; continue;
 }
 0x40cbba => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x40cbc7; continue; }
  pc = 0x40cbbf; continue;
 }
 0x40cbbf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40cbc3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x40cbc7; continue;
 }
 0x40cbc7 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cbd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cbd0); }
 let mut pc: u32 = 0x40cbd0;
 loop { match pc {
 0x40cbd0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x500a98u32; cpu.push(v); }
  cpu.push(0x40cbe6); f_00431210(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40cc11; continue; }
  pc = 0x40cbf5; continue;
 }
 0x40cbf5 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x40cbf8; continue;
 }
 0x40cbf8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x9b2188u32); cpu.push(0x40cc01); cpu.call(t);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x40cbf8; continue; }
  pc = 0x40cc10; continue;
 }
 0x40cc10 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x40cc11; continue;
 }
 0x40cc11 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x40cc17); f_00431580(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cc20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cc20); }
 let mut pc: u32 = 0x40cc20;
 loop { match pc {
 0x40cc20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc9ce20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cc30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cc30); }
 let mut pc: u32 = 0x40cc30;
 loop { match pc {
 0x40cc30 => {
  { let v: u32 = cpu.r32(0xb06164u32); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x2u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xb06164u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cc40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cc40); }
 let mut pc: u32 = 0x40cc40;
 loop { match pc {
 0x40cc40 => {
  { let v: u32 = cpu.r32(0x4df7d8u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40cc92; continue; }
  pc = 0x40cc4f; continue;
 }
 0x40cc4f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x4df7d8u32; cpu.edi = v; }
  pc = 0x40cc58; continue;
 }
 0x40cc58 => {
  { let v: u32 = cpu.edx; cpu.esi = v; }
  pc = 0x40cc5a; continue;
 }
 0x40cc5a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x40cc7e; continue; }
  pc = 0x40cc62; continue;
 }
 0x40cc62 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40cc7a; continue; }
  pc = 0x40cc66; continue;
 }
 0x40cc66 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x40cc7e; continue; }
  pc = 0x40cc70; continue;
 }
 0x40cc70 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40cc5a; continue; }
  pc = 0x40cc7a; continue;
 }
 0x40cc7a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40cc83; continue;
 }
 0x40cc7e => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x40cc83; continue;
 }
 0x40cc83 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40cc99; continue; }
  pc = 0x40cc87; continue;
 }
 0x40cc87 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40cc58; continue; }
  pc = 0x40cc92; continue;
 }
 0x40cc92 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40cc99 => {
  { let v: u32 = cpu.r32(0x4df7dcu32.wrapping_add(cpu.ebp.wrapping_mul(8))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ccb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ccb0); }
 let mut pc: u32 = 0x40ccb0;
 loop { match pc {
 0x40ccb0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40ccc1); f_0042f030(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ccd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ccd0); }
 let mut pc: u32 = 0x40ccd0;
 loop { match pc {
 0x40ccd0 => {
  { let v = 0x9b217cu32; cpu.push(v); }
  { let v = 0x9b2178u32; cpu.push(v); }
  { let v = 0x9b2174u32; cpu.push(v); }
  cpu.push(0x40cce4); f_0041e0a0(cpu);
  { let v: u32 = cpu.r32(0xc9f2d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb1286cu32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.r32(0xb06208u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x9b2170u32, v); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b2180u32, v); }
  { let v: u32 = cpu.r32(0xb12868u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x9b2168u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x9b216cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cd20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cd20); }
 let mut pc: u32 = 0x40cd20;
 loop { match pc {
 0x40cd20 => {
  { let v: u32 = cpu.r32(0xc987a4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc98790u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xc98794u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b21bcu32, v); }
  { let v: u32 = cpu.r32(0xc98804u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x9b21acu32, v); }
  { let v: u32 = cpu.r32(0xc98800u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x9b21b0u32, v); }
  { let v: u32 = cpu.r32(0xc987d4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b21c4u32, v); }
  { let v: u32 = cpu.r32(0xc987e0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x9b21c0u32, v); }
  { let v: u32 = cpu.r32(0xc98754u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x9b21b8u32, v); }
  { let v: u32 = cpu.r32(0xc98758u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9b21b4u32, v); }
  { let v: u32 = cpu.r32(0xc987b0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x9b2198u32, v); }
  { let v: u32 = cpu.r32(0xc9878cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x9b219cu32, v); }
  { let v: u32 = cpu.r32(0xc98788u32); cpu.edx = v; }
  { let v: u32 = 0x42c460u32; cpu.w32(0x9b21fcu32, v); }
  { let v: u32 = 0x40cba0u32; cpu.w32(0x9b21ecu32, v); }
  { let v: u32 = 0x42f330u32; cpu.w32(0x9b21f8u32, v); }
  { let v: u32 = 0x42ed20u32; cpu.w32(0x9b21f0u32, v); }
  { let v: u32 = 0x40ccb0u32; cpu.w32(0x9b21f4u32, v); }
  { let v: u32 = 0x415c30u32; cpu.w32(0x9b21c8u32, v); }
  { let v: u32 = 0x431090u32; cpu.w32(0x9b21d4u32, v); }
  { let v: u32 = 0x40cbd0u32; cpu.w32(0x9b21ccu32, v); }
  { let v: u32 = 0x431060u32; cpu.w32(0x9b21d0u32, v); }
  { let v: u32 = 0x4311c0u32; cpu.w32(0x9b21d8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x9b21a8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x9b21a0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x9b21a4u32, v); }
  { let v: u32 = 0x43ed80u32; cpu.w32(0x9b21e0u32, v); }
  { let v: u32 = 0x43ea80u32; cpu.w32(0x9b21dcu32, v); }
  { let v: u32 = 0x41c4e0u32; cpu.w32(0x9b21e4u32, v); }
  { let v: u32 = 0x41c520u32; cpu.w32(0x9b21e8u32, v); }
  { let v: u32 = 0x42d340u32; cpu.w32(0x9b2204u32, v); }
  { let v: u32 = 0x40cc20u32; cpu.w32(0x9b2210u32, v); }
  { let v: u32 = 0x45a670u32; cpu.w32(0x9b220cu32, v); }
  { let v: u32 = 0x42d110u32; cpu.w32(0x9b2200u32, v); }
  { let v: u32 = 0x42d2a0u32; cpu.w32(0x9b2208u32, v); }
  { let v: u32 = 0x4584e0u32; cpu.w32(0x9b2214u32, v); }
  { let v: u32 = 0x458560u32; cpu.w32(0x9b2218u32, v); }
  { let v: u32 = 0x42ce30u32; cpu.w32(0x9b221cu32, v); }
  { let v: u32 = 0x42eda0u32; cpu.w32(0x9b2220u32, v); }
  { let v: u32 = 0x40cc30u32; cpu.w32(0x9b2224u32, v); }
  { let v: u32 = 0x40cc40u32; cpu.w32(0x9b2228u32, v); }
  { let v: u32 = 0x41f1a0u32; cpu.w32(0x9b222cu32, v); }
  { let v: u32 = 0x41f180u32; cpu.w32(0x9b2230u32, v); }
  { let v: u32 = 0x41f090u32; cpu.w32(0x9b2234u32, v); }
  { let v: u32 = 0x41f1f0u32; cpu.w32(0x9b2238u32, v); }
  { let v: u32 = 0x41efd0u32; cpu.w32(0x9b223cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cee0); }
 let mut pc: u32 = 0x40cee0;
 loop { match pc {
 0x40cee0 => {
  { let v = 0xb11440u32; cpu.push(v); }
  let t = cpu.r32(0xc98744u32); cpu.push(0x40ceeb); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  f_00499460(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cf00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cf00); }
 let mut pc: u32 = 0x40cf00;
 loop { match pc {
 0x40cf00 => {
  cpu.push(0x40cf05); f_0043ec30(cpu);
  let t = cpu.r32(0xc9875cu32); cpu.push(0x40cf0b); cpu.call(t);
  pc = 0x4392d0; continue;
 }
 0x438fa0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x438fa9); f_00438f50(cpu);
  cpu.push(0x438fae); f_0045a670(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x6630f8u32; cpu.edi = v; }
  pc = 0x438fb7; continue;
 }
 0x438fb7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.edi); }
  if cpu.zf { pc = 0x438fda; continue; }
  pc = 0x438fbe; continue;
 }
 0x438fbe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x438fd3; continue; }
  pc = 0x438fc7; continue;
 }
 0x438fc7 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x438fc9; continue;
 }
 0x438fc9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x438fc9; continue; }
  pc = 0x438fd3; continue;
 }
 0x438fd3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.edi); }
  if !cpu.zf { pc = 0x438fbe; continue; }
  pc = 0x438fda; continue;
 }
 0x438fda => {
  { let v: u32 = cpu.edi.wrapping_add(0x10u32); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x6631c8u32); }
  if cpu.cf { pc = 0x438fb7; continue; }
  pc = 0x438fe5; continue;
 }
 0x438fe5 => {
  cpu.push(0x438fea); f_0045a670(cpu);
  { let v: u32 = cpu.r32(0xad6558u32); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ecx)), 0x2u32); }
  if !cpu.zf { pc = 0x43901a; continue; }
  pc = 0x438ff6; continue;
 }
 0x438ff6 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.edx & 0x3ffu32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 10u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e6018u32; cpu.push(v); }
  cpu.push(0x439017); f_0042d2a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x43901a; continue;
 }
 0x43901a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4392d0 => {
  pc = 0x438fa0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040cf10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40cf10); }
 let mut pc: u32 = 0x40cf10;
 loop { match pc {
 0x40cf10 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1b8u32; cpu.push(v); }
  cpu.push(0x40cf21); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40cf33; continue; }
  pc = 0x40cf28; continue;
 }
 0x40cf28 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40cf2f); f_004ab690(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x40cf35; continue;
 }
 0x40cf33 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x40cf35; continue;
 }
 0x40cf35 => {
  { let v: u32 = cpu.r32(0xb12868u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xb1286cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = 0x9b2ad8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x50u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x5cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x40cfb5); f_004a1600(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x40d014; continue; }
  pc = 0x40cfcb; continue;
 }
 0x40cfcb => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40cfe6); f_00441d00(cpu);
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
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40d031; continue;
 }
 0x40d014 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40d01f); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x40d031; continue;
 }
 0x40d031 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x40d038); cpu.call(t);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x40d097; continue; }
  pc = 0x40d04e; continue;
 }
 0x40d04e => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40d069); f_00441d00(cpu);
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
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40d0b4; continue;
 }
 0x40d097 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40d0a2); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x40d0b4; continue;
 }
 0x40d0b4 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40d0bb); f_004ac120(cpu);
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40d15d; continue; }
  pc = 0x40d0c7; continue;
 }
 0x40d0c7 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x40d15d; continue; }
  pc = 0x40d0d9; continue;
 }
 0x40d0d9 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d0f8); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40d131); f_00499090(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40d139); f_004abba0(cpu);
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40d15d; continue; }
  pc = 0x40d141; continue;
 }
 0x40d141 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x40d15d; continue; }
  pc = 0x40d152; continue;
 }
 0x40d152 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40d15d; continue; }
  pc = 0x40d156; continue;
 }
 0x40d156 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40d15d); f_00405520(cpu);
  pc = 0x40d15d; continue;
 }
 0x40d15d => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40d1e0; continue; }
  pc = 0x40d165; continue;
 }
 0x40d165 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x40d1e0; continue; }
  pc = 0x40d173; continue;
 }
 0x40d173 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d192); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40d1cb); f_00499090(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40d1d3); f_004abc70(cpu);
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40d1e0; continue; }
  pc = 0x40d1db; continue;
 }
 0x40d1db => {
  cpu.push(0x40d1e0); f_004053c0(cpu);
  pc = 0x40d1e0; continue;
 }
 0x40d1e0 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40d25f; continue; }
  pc = 0x40d1e8; continue;
 }
 0x40d1e8 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x40d25f; continue; }
  pc = 0x40d1f6; continue;
 }
 0x40d1f6 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d215); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40d24e); f_00499090(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40d256); f_004abd40(cpu);
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40d25f); f_0049a0c0(cpu);
  pc = 0x40d25f; continue;
 }
 0x40d25f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x40d26a); f_00498c10(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d280); }
 let mut pc: u32 = 0x40d280;
 loop { match pc {
 0x40d280 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  cpu.push(0x40d288); f_0040cd20(cpu);
  cpu.push(0x40d28d); f_0040ccd0(cpu);
  { let v: u32 = cpu.r32(0x9b218cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40d300; continue; }
  pc = 0x40d296; continue;
 }
 0x40d296 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40d2b8; continue; }
  pc = 0x40d29f; continue;
 }
 0x40d29f => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d2a9); f_0040d310(cpu);
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d2b8); f_0049ed90(cpu);
  pc = 0x40d2b8; continue;
 }
 0x40d2b8 => {
  let t = cpu.r32(0x9b218cu32); cpu.push(0x40d2be); cpu.call(t);
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40d2c8); f_004a29b0(cpu);
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40d300; continue; }
  pc = 0x40d2d2; continue;
 }
 0x40d2d2 => {
  { let v = (cpu.r32(0xb12868u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0xb1286cu32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x40d300); f_0049ed90(cpu);
  pc = 0x40d300; continue;
 }
 0x40d300 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d310); }
 let mut pc: u32 = 0x40d310;
 loop { match pc {
 0x40d310 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp & 0xfffffff8u32; cpu.esp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x500b9cu32); cpu.ecx = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4dfa60u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40d353); f_004c2452(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x4u32); }
  if cpu.zf { pc = 0x40d3bb; continue; }
  pc = 0x40d35b; continue;
 }
 0x40d35b => {
  { let v: u32 = cpu.r32(0xb12868u32); cpu.eax = v; }
  { let v: u32 = 0x41c80000u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0xffffffceu32); cpu.eax = v; }
  { let v: u32 = 0x41c80000u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb1286cu32); cpu.eax = v; }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40d3bb => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = 0x4u32; cpu.edi = v; }
  pc = 0x40d3c4; continue;
 }
 0x40d3c4 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x40d3d1); f_004c22df(cpu);
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.zf { pc = 0x40d3c4; continue; }
  pc = 0x40d3dc; continue;
 }
 0x40d3dc => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax & cpu.edi; cpu.eax = v; }
  { let v = cpu.st(0) - cpu.rf32(0x4d5418u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.eax & cpu.r32(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax & cpu.r32(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4d5418u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x4d5418u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & cpu.r32(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4d5418u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0xb12868u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.shr32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax & cpu.r32(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = (cpu.r32(0xb1286cu32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.esp).wrapping_add(cpu.ecx.wrapping_mul(4)))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d4f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d4f0); }
 let mut pc: u32 = 0x40d4f0;
 loop { match pc {
 0x40d4f0 => {
  { let v: u32 = cpu.r32(0xad6c80u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x501194u32, v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40d50b; continue; }
  pc = 0x40d506; continue;
 }
 0x40d506 => {
  cpu.push(0x40d50b); f_0042e060(cpu);
  pc = 0x40d50b; continue;
 }
 0x40d50b => {
  { let v: u32 = 0x0u32; cpu.w32(0x501190u32, v); }
  f_0040ad60(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d520); }
 let mut pc: u32 = 0x40d520;
 loop { match pc {
 0x40d520 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x501150u32, v); }
  { let v: u32 = 0x1u32; cpu.w32(0x501190u32, v); }
  f_0040d690(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d540); }
 let mut pc: u32 = 0x40d540;
 loop { match pc {
 0x40d540 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  cpu.push(0x40d555); f_00418cc0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d560); }
 let mut pc: u32 = 0x40d560;
 loop { match pc {
 0x40d560 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d57f); f_00418ec0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d580); }
 let mut pc: u32 = 0x40d580;
 loop { match pc {
 0x40d580 => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40d586); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x40d59a; continue; }
  pc = 0x40d58b; continue;
 }
 0x40d58b => {
  { let v = 0x4dfa6cu32; cpu.push(v); }
  cpu.push(0x40d595); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40d59a => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40d5a7); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40d5c0; continue; }
  pc = 0x40d5ac; continue;
 }
 0x40d5ac => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x40d5b3); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d5b9); f_004c25ec(cpu);
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40d5c0; continue;
 }
 0x40d5c0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40d5cc); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d5d5); f_0040d540(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d5e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d5e0); }
 let mut pc: u32 = 0x40d5e0;
 loop { match pc {
 0x40d5e0 => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40d5e6); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x40d5fa; continue; }
  pc = 0x40d5eb; continue;
 }
 0x40d5eb => {
  { let v = 0x4dfa90u32; cpu.push(v); }
  cpu.push(0x40d5f5); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40d5fa => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40d60b); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d611); f_004c2486(cpu);
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x40d61a); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d620); f_004c2486(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x40d62a); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40d643; continue; }
  pc = 0x40d62f; continue;
 }
 0x40d62f => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x40d636); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d63c); f_004c25ec(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40d643; continue;
 }
 0x40d643 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x40d64f); f_0042cb60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40d65a); f_0040d560(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d670); }
 let mut pc: u32 = 0x40d670;
 loop { match pc {
 0x40d670 => {
  cpu.push(0x40d675); f_00408470(cpu);
  { let v: u32 = cpu.r32(0x500c14u32); cpu.eax = v; }
  { let v = 0x500be0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40d688); f_00402ab0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d690); }
 let mut pc: u32 = 0x40d690;
 loop { match pc {
 0x40d690 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40d697); f_0045e910(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d6a0); }
 let mut pc: u32 = 0x40d6a0;
 loop { match pc {
 0x40d6a0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1086u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x500c20u32); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x38u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40d7ba; continue; }
  pc = 0x40d6c8; continue;
 }
 0x40d6c8 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40d7ba; continue; }
  pc = 0x40d6d5; continue;
 }
 0x40d6d5 => {
  { let v = 0x1e8u32; cpu.push(v); }
  cpu.push(0x40d6df); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40d6fb; continue; }
  pc = 0x40d6f2; continue;
 }
 0x40d6f2 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40d6f9); f_004a4750(cpu);
  pc = 0x40d6fd; continue;
 }
 0x40d6fb => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40d6fd; continue;
 }
 0x40d6fd => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x9b2ad8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x4dfabcu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x501170u32, v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40d743); f_0040d310(cpu);
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40d754); f_004a1600(cpu);
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v = 0x40d8e0u32; cpu.push(v); }
  cpu.push(0x40d764); f_004a4ab0(cpu);
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v = 0x3f4ccccdu32; cpu.push(v); }
  { let v = 0x9b2a98u32; cpu.push(v); }
  cpu.push(0x40d779); f_004a4de0(cpu);
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40d786); f_0049e7a0(cpu);
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v = 0x9b22e0u32; cpu.push(v); }
  { let v = 0x9b22e0u32; cpu.push(v); }
  { let v = 0x500d38u32; cpu.push(v); }
  cpu.push(0x40d7a0); f_0041af60(cpu);
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v = 0x9b17d8u32; cpu.push(v); }
  { let v = 0x9b17d8u32; cpu.push(v); }
  { let v = 0x500d38u32; cpu.push(v); }
  cpu.push(0x40d7ba); f_0041af60(cpu);
  pc = 0x40d7ba; continue;
 }
 0x40d7ba => {
  { let v: u32 = cpu.r32(0x500c20u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x40d7da; continue; }
  pc = 0x40d7c6; continue;
 }
 0x40d7c6 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40d7da; continue; }
  pc = 0x40d7d0; continue;
 }
 0x40d7d0 => {
  { let v = 0x9b17d8u32; cpu.push(v); }
  cpu.push(0x40d7da); f_004a0610(cpu);
  pc = 0x40d7da; continue;
 }
 0x40d7da => {
  { let v: u32 = cpu.r32(0x500c18u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x501174u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40d899; continue; }
  pc = 0x40d7f1; continue;
 }
 0x40d7f1 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x40d899; continue; }
  pc = 0x40d7f9; continue;
 }
 0x40d7f9 => {
  { let v = 0x180u32; cpu.push(v); }
  cpu.push(0x40d803); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x1u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40d81f; continue; }
  pc = 0x40d816; continue;
 }
 0x40d816 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40d81d); f_00416530(cpu);
  pc = 0x40d821; continue;
 }
 0x40d81f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40d821; continue;
 }
 0x40d821 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x3e4ccccdu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x9b2ad8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x501174u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f000000u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x43fa0000u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x42c80000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40d879); f_00416650(cpu);
  { let v: u32 = cpu.r32(0x501174u32); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40d886); f_004a01e0(cpu);
  { let v: u32 = cpu.r32(0x501174u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x40d893); f_0049e9c0(cpu);
  { let v: u32 = cpu.r32(0x501174u32); cpu.ecx = v; }
  pc = 0x40d899; continue;
 }
 0x40d899 => {
  { let v: u32 = cpu.r32(0x500c18u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40d8bb; continue; }
  pc = 0x40d8a6; continue;
 }
 0x40d8a6 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40d8bb; continue; }
  pc = 0x40d8aa; continue;
 }
 0x40d8aa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x40d8b1); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x501174u32, v); }
  pc = 0x40d8bb; continue;
 }
 0x40d8bb => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40d8c5); f_004a44f0(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x44u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d8e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d8e0); }
 let mut pc: u32 = 0x40d8e0;
 loop { match pc {
 0x40d8e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d8ea); f_0042c460(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d8f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d8f0); }
 let mut pc: u32 = 0x40d8f0;
 loop { match pc {
 0x40d8f0 => {
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  pc = 0x4a44c0; continue;
 }
 0x4a3da0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x4a3df4; continue; }
  pc = 0x4a3db1; continue;
 }
 0x4a3db1 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4a3dba; continue; }
  pc = 0x4a3db5; continue;
 }
 0x4a3db5 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4a3dc9; continue; }
  pc = 0x4a3dba; continue;
 }
 0x4a3dba => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4a3dc6); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4a3dc9; continue;
 }
 0x4a3dc9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xe8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4a3def; continue; }
  pc = 0x4a3dda; continue;
 }
 0x4a3dda => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4a3def; continue; }
  pc = 0x4a3de1; continue;
 }
 0x4a3de1 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x9b21f8u32); cpu.push(0x4a3dec); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4a3def; continue;
 }
 0x4a3def => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4a3db1; continue; }
  pc = 0x4a3df4; continue;
 }
 0x4a3df4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4a44c0 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4a44d4; continue; }
  pc = 0x4a44c7; continue;
 }
 0x4a44c7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4a44d4; continue; }
  pc = 0x4a44cd; continue;
 }
 0x4a44cd => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x4a3da0; continue;
 }
 0x4a44d4 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4a44e8; continue; }
  pc = 0x4a44db; continue;
 }
 0x4a44db => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4a44e8; continue; }
  pc = 0x4a44e1; continue;
 }
 0x4a44e1 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x4a3da0; continue;
 }
 0x4a44e8 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d900); }
 let mut pc: u32 = 0x40d900;
 loop { match pc {
 0x40d900 => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  cpu.push(0x40d90b); f_0049f370(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x40d919; continue; }
  pc = 0x40d90f; continue;
 }
 0x40d90f => {
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  f_00498cd0(cpu); return;
 }
 0x40d919 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d920); }
 let mut pc: u32 = 0x40d920;
 loop { match pc {
 0x40d920 => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  cpu.push(0x40d92b); f_0049f370(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x40d944; continue; }
  pc = 0x40d92f; continue;
 }
 0x40d92f => {
  { let v: u32 = cpu.r32(0x501178u32); cpu.eax = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40d93f); f_00498c10(cpu);
  f_0041da00(cpu); return;
 }
 0x40d944 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040d950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40d950); }
 let mut pc: u32 = 0x40d950;
 loop { match pc {
 0x40d950 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1120u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x44u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1acu32; cpu.push(v); }
  cpu.push(0x40d976); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40da9d; continue; }
  pc = 0x40d98d; continue;
 }
 0x40d98d => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x40d994); f_0049d320(cpu);
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x164u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = 0x0u8; cpu.w8(0x168u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x17cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x170u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x174u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x178u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x40d9db); f_0049f640(cpu);
  { let v: u32 = 0xc1a00000u32; cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x190u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x198u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x19cu32.wrapping_add(cpu.esi), v); }
  { let v = 0x168u32; cpu.push(v); }
  { let v: u32 = 0xffffb1e0u32; cpu.w32(0x1a0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x4d541cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x1u8; cpu.w8(0xe4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x40da14); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = 0x2u8; cpu.w8(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40da2d; continue; }
  pc = 0x40da24; continue;
 }
 0x40da24 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40da2b); f_004ae850(cpu);
  pc = 0x40da2f; continue;
 }
 0x40da2d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40da2f; continue;
 }
 0x40da2f => {
  { let v = 0x168u32; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1a4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x40da44); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = 0x3u8; cpu.w8(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40da5d; continue; }
  pc = 0x40da54; continue;
 }
 0x40da54 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40da5b); f_004ae850(cpu);
  pc = 0x40da5f; continue;
 }
 0x40da5d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40da5f; continue;
 }
 0x40da5f => {
  { let v = 0x160u32; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1a8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x40da74); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = 0x4u8; cpu.w8(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40da93; continue; }
  pc = 0x40da84; continue;
 }
 0x40da84 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40da8b); f_0040f640(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x18cu32.wrapping_add(cpu.esi), v); }
  pc = 0x40da9f; continue;
 }
 0x40da93 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18cu32.wrapping_add(cpu.esi), v); }
  pc = 0x40da9f; continue;
 }
 0x40da9d => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x40da9f; continue;
 }
 0x40da9f => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x9b2ad8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4dfb10u32; cpu.push(v); }
  { let v: u32 = cpu.ebp | 0xffffffffu32; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x41a00000u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x41a00000u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x43c80000u32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x43960000u32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40db02); f_004a1600(cpu);
  { let v = 0x19cu32; cpu.push(v); }
  cpu.push(0x40db0c); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0x5u32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40db2a; continue; }
  pc = 0x40db1f; continue;
 }
 0x40db1f => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40db26); f_004ac830(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x40db2c; continue;
 }
 0x40db2a => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x40db2c; continue;
 }
 0x40db2c => {
  { let v: u32 = cpu.ebp; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18cu32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x40db42); f_004a01a0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0x4df6b0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.push(0x40db5f); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x9b2ad8u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x40db6d); cpu.call(t);
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x64u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x4dfb08u32; cpu.push(v); }
  cpu.push(0x40db83); f_00405840(cpu);
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40db8a); f_004ad010(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x4dfb00u32; cpu.push(v); }
  cpu.push(0x40dba1); f_00405840(cpu);
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40dba8); f_004ad010(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x4dfafcu32; cpu.push(v); }
  cpu.push(0x40dbbf); f_00405840(cpu);
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40dbc6); f_004ad010(cpu);
  { let v: u32 = 0x64u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x40dbce; continue;
 }
 0x40dbce => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x40dbd5); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = 0x6u32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40dca6; continue; }
  pc = 0x40dbee; continue;
 }
 0x40dbee => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4dfaf8u32; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x40dc53; continue; }
  pc = 0x40dc01; continue;
 }
 0x40dc01 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40dc1c); f_00441d00(cpu);
  { let v: u32 = 0x4dfaf8u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40dc6c; continue;
 }
 0x40dc53 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40dc5e); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x40dc6c; continue;
 }
 0x40dc6c => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x7u8; cpu.w8(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x4dfaf4u32; cpu.push(v); }
  cpu.push(0x40dc82); f_00405840(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x8u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x4dfaecu32; cpu.push(v); }
  cpu.push(0x40dc98); f_00405840(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40dca4); f_0040deb0(cpu);
  pc = 0x40dca8; continue;
 }
 0x40dca6 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40dca8; continue;
 }
 0x40dca8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40dcb8); f_004ace60(cpu);
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x40dcbf); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = 0x9u32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40dd90; continue; }
  pc = 0x40dcd8; continue;
 }
 0x40dcd8 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4dfae8u32; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x40dd3d; continue; }
  pc = 0x40dceb; continue;
 }
 0x40dceb => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40dd06); f_00441d00(cpu);
  { let v: u32 = 0x4dfae8u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40dd56; continue;
 }
 0x40dd3d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40dd48); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x40dd56; continue;
 }
 0x40dd56 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0xau8; cpu.w8(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4dfae4u32; cpu.push(v); }
  cpu.push(0x40dd6c); f_00405840(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0xbu8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4dfadcu32; cpu.push(v); }
  cpu.push(0x40dd82); f_00405840(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x9u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40dd8e); f_0040deb0(cpu);
  pc = 0x40dd92; continue;
 }
 0x40dd90 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40dd92; continue;
 }
 0x40dd92 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40dda2); f_004ace60(cpu);
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x40dda9); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = 0xcu32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40de7a; continue; }
  pc = 0x40ddc2; continue;
 }
 0x40ddc2 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4dfad8u32; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x40de27; continue; }
  pc = 0x40ddd5; continue;
 }
 0x40ddd5 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40ddf0); f_00441d00(cpu);
  { let v: u32 = 0x4dfad8u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40de40; continue;
 }
 0x40de27 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40de32); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x40de40; continue;
 }
 0x40de40 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0xdu8; cpu.w8(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4dfad4u32; cpu.push(v); }
  cpu.push(0x40de56); f_00405840(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0xeu8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4dfaccu32; cpu.push(v); }
  cpu.push(0x40de6c); f_00405840(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0xcu8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40de78); f_0040deb0(cpu);
  pc = 0x40de7c; continue;
 }
 0x40de7a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40de7c; continue;
 }
 0x40de7c => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40de8c); f_004ace60(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x40dbce; continue; }
  pc = 0x40de9b; continue;
 }
 0x40de9b => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x50u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040deb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40deb0); }
 let mut pc: u32 = 0x40deb0;
 loop { match pc {
 0x40deb0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d115eu32; cpu.push(v); }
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
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x4add40u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d546cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x40def5); f_004c2140(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x4d545cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x3u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x40df2a; continue; }
  pc = 0x40df16; continue;
 }
 0x40df16 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x40df2a; continue; }
  pc = 0x40df1a; continue;
 }
 0x40df1a => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x40df21); f_004053b0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40df27); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40df2a; continue;
 }
 0x40df2a => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x40df5b; continue; }
  pc = 0x40df43; continue;
 }
 0x40df43 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x40df5b; continue; }
  pc = 0x40df47; continue;
 }
 0x40df47 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x40df4e); f_004053b0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40df54); f_004c2085(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40df5b; continue;
 }
 0x40df5b => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x40df8d; continue; }
  pc = 0x40df75; continue;
 }
 0x40df75 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x40df8d; continue; }
  pc = 0x40df79; continue;
 }
 0x40df79 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x40df80); f_004053b0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40df86); f_004c2085(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40df8d; continue;
 }
 0x40df8d => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40dfb6; continue; }
  pc = 0x40df99; continue;
 }
 0x40df99 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.sf { pc = 0x40dfb6; continue; }
  pc = 0x40dfa2; continue;
 }
 0x40dfa2 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x40dfa9); f_004053b0(cpu);
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x40dfaf); f_004c2085(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40dfb6; continue;
 }
 0x40dfb6 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u8 = 0x0u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40dfda; continue; }
  pc = 0x40dfbf; continue;
 }
 0x40dfbf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x40dfda; continue; }
  pc = 0x40dfc8; continue;
 }
 0x40dfc8 => {
  cpu.push(0x40dfcd); f_004053b0(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40dfd7); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40dfda; continue;
 }
 0x40dfda => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40dff8; continue; }
  pc = 0x40dfe6; continue;
 }
 0x40dfe6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  if !cpu.sf { pc = 0x40dff8; continue; }
  pc = 0x40dfef; continue;
 }
 0x40dfef => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40dff8); f_00405520(cpu);
  pc = 0x40dff8; continue;
 }
 0x40dff8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040e010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40e010); }
 let mut pc: u32 = 0x40e010;
 loop { match pc {
 0x40e010 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40e016); f_0042cb50(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x40e02a; continue; }
  pc = 0x40e01b; continue;
 }
 0x40e01b => {
  { let v = 0x4dfb24u32; cpu.push(v); }
  cpu.push(0x40e025); f_0042d110(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40e02a => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40e031); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40e037); f_004c2511(cpu);
  { let v: u32 = cpu.r32(0x501188u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x4df7b8u32, v); }
  if cpu.zf { pc = 0x40e068; continue; }
  pc = 0x40e058; continue;
 }
 0x40e058 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40e063; continue; }
  pc = 0x40e05c; continue;
 }
 0x40e05c => {
  cpu.push(0x40e061); f_004a3f60(cpu);
  pc = 0x40e068; continue;
 }
 0x40e063 => {
  cpu.push(0x40e068); f_004a3ed0(cpu);
  pc = 0x40e068; continue;
 }
 0x40e068 => {
  { let v: u32 = cpu.r32(0x501180u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40e082; continue; }
  pc = 0x40e072; continue;
 }
 0x40e072 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40e07d; continue; }
  pc = 0x40e076; continue;
 }
 0x40e076 => {
  cpu.push(0x40e07b); f_004a3f60(cpu);
  pc = 0x40e082; continue;
 }
 0x40e07d => {
  cpu.push(0x40e082); f_004a3ed0(cpu);
  pc = 0x40e082; continue;
 }
 0x40e082 => {
  { let v: u32 = cpu.r32(0x501184u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40e09c; continue; }
  pc = 0x40e08c; continue;
 }
 0x40e08c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40e097; continue; }
  pc = 0x40e090; continue;
 }
 0x40e090 => {
  cpu.push(0x40e095); f_004a3f60(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40e097 => {
  cpu.push(0x40e09c); f_004a3ed0(cpu);
  pc = 0x40e09c; continue;
 }
 0x40e09c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040e0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40e0a0); }
 let mut pc: u32 = 0x40e0a0;
 loop { match pc {
 0x40e0a0 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40e0af; continue; }
  pc = 0x40e0aa; continue;
 }
 0x40e0aa => {
  pc = 0x4a4e60; continue;
 }
 0x40e0af => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4a4e60 => {
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4a4e6f; continue; }
  pc = 0x4a4e6a; continue;
 }
 0x4a4e6a => {
  pc = 0x4a5980; continue;
 }
 0x4a4e6f => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4a5980 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x12cu32; cpu.ecx = v; }
  { let v: u32 = 0x17cu32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x4a5996; continue;
 }
 0x4a5996 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x58u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x4a5996; continue; }
  pc = 0x4a59a2; continue;
 }
 0x4a59a2 => {
  { let v: u32 = 0x500a98u32; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.w32(0x68a4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x68a0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x68a8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x6898u32.wrapping_add(cpu.edi); cpu.ebp = v; }
  if !cpu.zf { pc = 0x4a59e2; continue; }
  pc = 0x4a59c5; continue;
 }
 0x4a59c5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x4a59cf); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x4a5ab3; continue;
 }
 0x4a59e2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x4a5a01; continue; }
  pc = 0x4a59e9; continue;
 }
 0x4a59e9 => {
  { let v: u32 = 0x500a98u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x4a5a7b; continue;
 }
 0x4a5a01 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x500a98u32); }
  if cpu.zf { pc = 0x4a5ab3; continue; }
  pc = 0x4a5a0d; continue;
 }
 0x4a5a0d => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x4a5a14); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x500a98u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4a5a65; continue; }
  pc = 0x4a5a20; continue;
 }
 0x4a5a20 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x500a98u32); }
  if cpu.cf { pc = 0x4a5a65; continue; }
  pc = 0x4a5a2d; continue;
 }
 0x4a5a2d => {
  { let v: u8 = cpu.r8(0x500a98u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x500a98u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4a5a54; continue; }
  pc = 0x4a5a40; continue;
 }
 0x4a5a40 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x500a98u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4a5a40; continue; }
  pc = 0x4a5a54; continue;
 }
 0x4a5a54 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4a5ab3; continue;
 }
 0x4a5a65 => {
  { let v: u32 = 0x500a98u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x4a5a7b; continue;
 }
 0x4a5a7b => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x4a5a82); f_00441d00(cpu);
  { let v: u32 = 0x500a98u32; cpu.edi = v; }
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
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4a5ab3; continue;
 }
 0x4a5ab3 => {
  { let v: u32 = cpu.r32(0x689cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x4a5ac3; continue; }
  pc = 0x4a5abd; continue;
 }
 0x4a5abd => {
  { let v: u32 = cpu.esi; cpu.w32(0x160u32.wrapping_add(cpu.eax), v); }
  pc = 0x4a5ac3; continue;
 }
 0x4a5ac3 => {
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
pub fn f_0040e360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40e360); }
 let mut pc: u32 = 0x40e360;
 loop { match pc {
 0x40e0b0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x501150u32); cpu.ecx = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d117bu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x44u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x40e1a2; continue; }
  pc = 0x40e0da; continue;
 }
 0x40e0da => {
  pc = cpu.r32(0x40e33cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x40e0e1 => {
  { let v = 0x4dfb4cu32; cpu.push(v); }
  cpu.push(0x40e0eb); f_004414c0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xbb8u32; cpu.eax = v; }
  pc = 0x40e1a2; continue;
 }
 0x40e0f8 => {
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501160u32, v); }
  pc = 0x40e17b; continue;
 }
 0x40e118 => {
  { let v: u32 = cpu.r32(0x500d44u32); cpu.ecx = v; }
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501160u32, v); }
  { let v: u32 = 0xbb8u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x501158u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50115cu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x501168u32, v); }
  pc = 0x40e1a2; continue;
 }
 0x40e15d => {
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501160u32, v); }
  pc = 0x40e17b; continue;
 }
 0x40e17b => {
  { let v = (cpu.r32(0xb06208u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x500d44u32); cpu.edx = v; }
  { let v: u32 = 0x3e8u32; cpu.eax = v; }
  { let v: u32 = 0x447a0000u32; cpu.w32(0x501158u32, v); }
  { let v = cpu.st(0); cpu.wf32(0x50115cu32, v); cpu.fpop(); }
  pc = 0x40e19c; continue;
 }
 0x40e19c => {
  { let v: u32 = cpu.edx; cpu.w32(0x501168u32, v); }
  pc = 0x40e1a2; continue;
 }
 0x40e1a2 => {
  { let v: u32 = cpu.r32(0x501150u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4dfb38u32; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x501150u32, v); }
  cpu.push(0x40e1c1); f_0043de20(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x40e1cb); f_0042c460(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x50u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40e1dd => {
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501160u32, v); }
  pc = 0x40e25d; continue;
 }
 0x40e1fd => {
  { let v: u32 = cpu.r32(0x500d48u32); cpu.edx = v; }
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501160u32, v); }
  { let v: u32 = 0xbb8u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x501158u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50115cu32, v); }
  pc = 0x40e19c; continue;
 }
 0x40e23f => {
  { let v: u32 = 0x3fc00000u32; cpu.w32(0x501154u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x501160u32, v); }
  pc = 0x40e25d; continue;
 }
 0x40e25d => {
  { let v = (cpu.r32(0xb06208u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x500d48u32); cpu.ecx = v; }
  { let v: u32 = 0x3e8u32; cpu.eax = v; }
  { let v: u32 = 0x447a0000u32; cpu.w32(0x501158u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x501168u32, v); }
  { let v = cpu.st(0); cpu.wf32(0x50115cu32, v); cpu.fpop(); }
  pc = 0x40e1a2; continue;
 }
 0x40e289 => {
  { let v: u32 = cpu.r32(0x4df7bcu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x40e295); f_0040b7c0(cpu);
  { let v: u32 = cpu.r32(0xb06160u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (cpu.sf == cpu.of) { pc = 0x40e2f0; continue; }
  pc = 0x40e2a2; continue;
 }
 0x40e2a2 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x40e2a9); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40e2ca; continue; }
  pc = 0x40e2bc; continue;
 }
 0x40e2bc => {
  { let v = 0x9b1d08u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40e2c8); f_00435a20(cpu);
  pc = 0x40e2cc; continue;
 }
 0x40e2ca => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40e2cc; continue;
 }
 0x40e2cc => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4df94cu32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40e2e6); f_00405840(cpu);
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40e2f0); f_004a2c60(cpu);
  pc = 0x40e2f0; continue;
 }
 0x40e2f0 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x501164u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501160u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501158u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50115cu32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501168u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x501150u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x50u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40e360 => {
  { let v: u32 = 0x0u32; cpu.w32(0x501150u32, v); }
  cpu.push(0x40e36f); f_0041da00(cpu);
  pc = 0x40e0b0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040e380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40e380); }
 let mut pc: u32 = 0x40e380;
 loop { match pc {
 0x40e380 => {
  { let v: u32 = cpu.r32(0xb12a44u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x500d4cu32, v); }
  if (cpu.sf != cpu.of) { pc = 0x40e3c6; continue; }
  pc = 0x40e39a; continue;
 }
 0x40e39a => {
  { let v: u32 = cpu.eax.wrapping_add(0x380u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40e3a5); f_004213a0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4dfb9cu32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v = 0x500d4cu32; cpu.push(v); }
  cpu.push(0x40e3ba); f_0043de20(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = 0x500d4cu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40e3c6 => {
  { let v: u32 = cpu.r32(0xb12a3cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x40e3df; continue; }
  pc = 0x40e3cf; continue;
 }
 0x40e3cf => {
  { let v: u32 = cpu.eax.wrapping_add(0x380u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40e3da); f_004213a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x40e3df; continue;
 }
 0x40e3df => {
  { let v: u32 = cpu.r32(0xb12a40u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x40e3f8; continue; }
  pc = 0x40e3e8; continue;
 }
 0x40e3e8 => {
  { let v: u32 = cpu.eax.wrapping_add(0x380u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40e3f3); f_004213a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x40e3f8; continue;
 }
 0x40e3f8 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x40e434; continue; }
  pc = 0x40e406; continue;
 }
 0x40e406 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x40e434; continue; }
  pc = 0x40e412; continue;
 }
 0x40e412 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4dfb84u32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v = 0x500d4cu32; cpu.push(v); }
  cpu.push(0x40e428); f_0043de20(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = 0x500d4cu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40e434 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x40e44a; continue; }
  pc = 0x40e442; continue;
 }
 0x40e442 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4dfb74u32; cpu.push(v); }
  pc = 0x40e45e; continue;
 }
 0x40e44a => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x40e479; continue; }
  pc = 0x40e458; continue;
 }
 0x40e458 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x4dfb64u32; cpu.push(v); }
  pc = 0x40e45e; continue;
 }
 0x40e45e => {
  { let v = 0x400u32; cpu.push(v); }
  { let v = 0x500d4cu32; cpu.push(v); }
  cpu.push(0x40e46d); f_0043de20(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = 0x500d4cu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x40e479 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x4dfb58u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040e490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40e490); }
 let mut pc: u32 = 0x40e490;
 loop { match pc {
 0x40e490 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d119bu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x408u32); cpu.esp = v; }
  cpu.push(0x40e4b0); f_0042cb50(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40e4c1; continue; }
  pc = 0x40e4b4; continue;
 }
 0x40e4b4 => {
  { let v = 0x4dfbe0u32; cpu.push(v); }
  cpu.push(0x40e4be); f_0042d110(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40e4c1; continue;
 }
 0x40e4c1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40e4c8); f_0040e380(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40e708; continue; }
  pc = 0x40e4d4; continue;
 }
 0x40e4d4 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x40e708; continue; }
  pc = 0x40e4e6; continue;
 }
 0x40e4e6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40e4f8); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x4dfbd4u32; cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x41cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x40e53a; continue; }
  pc = 0x40e515; continue;
 }
 0x40e515 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40e521); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x40e643; continue;
 }
 0x40e53a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x40e591; continue; }
  pc = 0x40e542; continue;
 }
 0x40e542 => {
  { let v: u32 = 0x4dfbd4u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40e55f); f_00441d00(cpu);
  { let v: u32 = 0x4dfbd4u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40e643; continue;
 }
 0x40e591 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4dfbd4u32); }
  if cpu.zf { pc = 0x40e643; continue; }
  pc = 0x40e59d; continue;
 }
 0x40e59d => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40e5a6); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4dfbd4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x40e5f7; continue; }
  pc = 0x40e5b3; continue;
 }
 0x40e5b3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x4dfbd4u32); }
  if cpu.cf { pc = 0x40e5f7; continue; }
  pc = 0x40e5c0; continue;
 }
 0x40e5c0 => {
  { let v: u8 = cpu.r8(0x4dfbd4u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x4dfbd4u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x40e5e8; continue; }
  pc = 0x40e5d3; continue;
 }
 0x40e5d3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x4dfbd4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x40e5d3; continue; }
  pc = 0x40e5e8; continue;
 }
 0x40e5e8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x40e643; continue;
 }
 0x40e5f7 => {
  { let v: u32 = 0x4dfbd4u32; cpu.edi = v; }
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
  cpu.push(0x40e616); f_00441d00(cpu);
  { let v: u32 = 0x4dfbd4u32; cpu.edi = v; }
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
  pc = 0x40e643; continue;
 }
 0x40e643 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40e64a); f_0042cb60(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40e6b3; continue; }
  pc = 0x40e653; continue;
 }
 0x40e653 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40e660; continue; }
  pc = 0x40e65b; continue;
 }
 0x40e65b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x40e662; continue;
 }
 0x40e660 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x40e662; continue;
 }
 0x40e662 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x40e67f); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x40e6b3; continue;
 }
 0x40e6b3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40e6c4); f_0042c7c0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x41cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  if cpu.zf { pc = 0x40e708; continue; }
  pc = 0x40e6db; continue;
 }
 0x40e6db => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x40e708; continue; }
  pc = 0x40e6ec; continue;
 }
 0x40e6ec => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40e708; continue; }
  pc = 0x40e6f0; continue;
 }
 0x40e6f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40e6ff; continue; }
  pc = 0x40e6f6; continue;
 }
 0x40e6f6 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40e6fc); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40e6ff; continue;
 }
 0x40e6ff => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40e705); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40e708; continue;
 }
 0x40e708 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40e70f); f_0042cb60(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40e715); f_004c2511(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4dfbacu32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x400u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x40e72a); f_0043de20(cpu);
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40e734); f_0042cec0(cpu);
  { let v: u32 = cpu.r32(0x42cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x414u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040e750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40e750); }
 let mut pc: u32 = 0x40e750;
 loop { match pc {
 0x40e750 => {
  { let v: u32 = cpu.r32(0xb061f8u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x40e9bf; continue; }
  pc = 0x40e760; continue;
 }
 0x40e760 => {
  { let v: u32 = cpu.r32(0x501198u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x40e7ab; continue; }
  pc = 0x40e769; continue;
 }
 0x40e769 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x40e79a; continue; }
  pc = 0x40e773; continue;
 }
 0x40e773 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x40e798; continue; }
  pc = 0x40e77c; continue;
 }
 0x40e77c => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x40e798; continue; }
  pc = 0x40e780; continue;
 }
 0x40e780 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x40e78f; continue; }
  pc = 0x40e786; continue;
 }
 0x40e786 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40e78c); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40e78f; continue;
 }
 0x40e78f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40e795); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40e798; continue;
 }
 0x40e798 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x40e79a; continue;
 }
 0x40e79a => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x40e7a0); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x501198u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x40e7ab; continue;
 }
 0x40e7ab => {
  { let v = 0x4dfd60u32; cpu.push(v); }
  cpu.push(0x40e7b5); f_0042cdd0(cpu);
  { let v = 0x4dfd54u32; cpu.push(v); }
  cpu.push(0x40e7bf); f_0042cdd0(cpu);
  { let v = 0x4dfd4cu32; cpu.push(v); }
  cpu.push(0x40e7c9); f_0042cdd0(cpu);
  { let v = 0x4dfd40u32; cpu.push(v); }
  cpu.push(0x40e7d3); f_0042cdd0(cpu);
  { let v = 0x4dfd30u32; cpu.push(v); }
  cpu.push(0x40e7dd); f_0042cdd0(cpu);
  { let v = 0x4dfd24u32; cpu.push(v); }
  cpu.push(0x40e7e7); f_0042cdd0(cpu);
  { let v = 0x4dfd18u32; cpu.push(v); }
  cpu.push(0x40e7f1); f_0042cdd0(cpu);
  { let v = 0x4dfd0cu32; cpu.push(v); }
  cpu.push(0x40e7fb); f_0042cdd0(cpu);
  { let v = 0x4dfd04u32; cpu.push(v); }
  cpu.push(0x40e805); f_0042cdd0(cpu);
  { let v = 0x4dfcf4u32; cpu.push(v); }
  cpu.push(0x40e80f); f_0042cdd0(cpu);
  { let v = 0x4dfce8u32; cpu.push(v); }
  cpu.push(0x40e819); f_0042cdd0(cpu);
  { let v = 0x4dfce0u32; cpu.push(v); }
  cpu.push(0x40e823); f_0042cdd0(cpu);
  { let v = 0x4dfcd4u32; cpu.push(v); }
  cpu.push(0x40e82d); f_0042cdd0(cpu);
  { let v = 0x4dfcc8u32; cpu.push(v); }
  cpu.push(0x40e837); f_0042cdd0(cpu);
  { let v = 0x4df6e0u32; cpu.push(v); }
  cpu.push(0x40e841); f_0042cdd0(cpu);
  { let v = 0x4df6ecu32; cpu.push(v); }
  cpu.push(0x40e84b); f_0042cdd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x4df6d8u32; cpu.push(v); }
  cpu.push(0x40e858); f_0042cdd0(cpu);
  { let v = 0x4df6d0u32; cpu.push(v); }
  cpu.push(0x40e862); f_0042cdd0(cpu);
  { let v = 0x4dfcbcu32; cpu.push(v); }
  cpu.push(0x40e86c); f_0042cdd0(cpu);
  { let v = 0x4dfcacu32; cpu.push(v); }
  cpu.push(0x40e876); f_0042cdd0(cpu);
  { let v = 0x4dfc9cu32; cpu.push(v); }
  cpu.push(0x40e880); f_0042cdd0(cpu);
  { let v = 0x4dfc88u32; cpu.push(v); }
  cpu.push(0x40e88a); f_0042cdd0(cpu);
  { let v = 0x4dfc74u32; cpu.push(v); }
  cpu.push(0x40e894); f_0042cdd0(cpu);
  { let v = 0x4dfc68u32; cpu.push(v); }
  cpu.push(0x40e89e); f_0042cdd0(cpu);
  { let v = 0x4dfc60u32; cpu.push(v); }
  cpu.push(0x40e8a8); f_0042cdd0(cpu);
  { let v = 0x4dfc58u32; cpu.push(v); }
  cpu.push(0x40e8b2); f_0042cdd0(cpu);
  { let v = 0x4dfc48u32; cpu.push(v); }
  cpu.push(0x40e8bc); f_0042cdd0(cpu);
  { let v = 0x4dfc38u32; cpu.push(v); }
  cpu.push(0x40e8c6); f_0042cdd0(cpu);
  { let v = 0x4dfc30u32; cpu.push(v); }
  cpu.push(0x40e8d0); f_0042cdd0(cpu);
  { let v = 0x4dfc28u32; cpu.push(v); }
  cpu.push(0x40e8da); f_0042cdd0(cpu);
  { let v = 0x4dfc1cu32; cpu.push(v); }
  cpu.push(0x40e8e4); f_0042cdd0(cpu);
  { let v = 0x4dfc0cu32; cpu.push(v); }
  cpu.push(0x40e8ee); f_0042cdd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v = 0x4dfc00u32; cpu.push(v); }
  cpu.push(0x40e8fb); f_0042cdd0(cpu);
  { let v: u32 = cpu.r32(0x501178u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x40e915; continue; }
  pc = 0x40e908; continue;
 }
 0x40e908 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x40e90f); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x501178u32, v); }
  pc = 0x40e915; continue;
 }
 0x40e915 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x40e92c; continue; }
  pc = 0x40e91f; continue;
 }
 0x40e91f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x40e926); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x501170u32, v); }
  pc = 0x40e92c; continue;
 }
 0x40e92c => {
  { let v: u32 = cpu.r32(0x501174u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x40e943; continue; }
  pc = 0x40e936; continue;
 }
 0x40e936 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x40e93d); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x501174u32, v); }
  pc = 0x40e943; continue;
 }
 0x40e943 => {
  { let v: u32 = cpu.r32(0x501180u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x40e95a; continue; }
  pc = 0x40e94d; continue;
 }
 0x40e94d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x40e954); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x501180u32, v); }
  pc = 0x40e95a; continue;
 }
 0x40e95a => {
  { let v: u32 = cpu.r32(0x501184u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x40e971; continue; }
  pc = 0x40e964; continue;
 }
 0x40e964 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x40e96b); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x501184u32, v); }
  pc = 0x40e971; continue;
 }
 0x40e971 => {
  { let v: u32 = cpu.r32(0x501188u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x40e988; continue; }
  pc = 0x40e97b; continue;
 }
 0x40e97b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x40e982); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x501188u32, v); }
  pc = 0x40e988; continue;
 }
 0x40e988 => {
  { let v: u32 = cpu.r32(0x50118cu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x40e99f; continue; }
  pc = 0x40e992; continue;
 }
 0x40e992 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x40e999); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x50118cu32, v); }
  pc = 0x40e99f; continue;
 }
 0x40e99f => {
  { let v: u32 = 0x500be0u32; cpu.ecx = v; }
  cpu.push(0x40e9a9); f_00402d30(cpu);
  let t = cpu.r32(0x9b2194u32); cpu.push(0x40e9af); cpu.call(t);
  { let v: u32 = 0x9b2510u32; cpu.ecx = v; }
  cpu.push(0x40e9b9); f_004a2b20(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0xb061f8u32, v); }
  pc = 0x40e9bf; continue;
 }
 0x40e9bf => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040f410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40f410); }
 let mut pc: u32 = 0x40f410;
 loop { match pc {
 0x40f410 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.ebx; cpu.push(v); }
  if cpu.zf { pc = 0x40f4bf; continue; }
  pc = 0x40f422; continue;
 }
 0x40f422 => {
  { let v: u8 = cpu.r8(0x190u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x40f43c; continue; }
  pc = 0x40f42c; continue;
 }
 0x40f42c => {
  { let v = 0x9b2290u32; cpu.push(v); }
  cpu.push(0x40f436); f_0040f5b0(cpu);
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  pc = 0x40f43c; continue;
 }
 0x40f43c => {
  { let v: u8 = cpu.r8(0x190u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x40f4bf; continue; }
  pc = 0x40f446; continue;
 }
 0x40f446 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40f450); f_0049eb00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  cpu.push(0x40f474); f_004c22b8(cpu);
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40f47e); f_004c22b8(cpu);
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40f488); f_004c22b8(cpu);
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40f492); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4dfe90u32; cpu.push(v); }
  cpu.push(0x40f49d); f_0043d610(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4dfe60u32; cpu.push(v); }
  cpu.push(0x40f4a8); f_0042f2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x40f4bf; continue; }
  pc = 0x40f4af; continue;
 }
 0x40f4af => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v = 0x9b2290u32; cpu.push(v); }
  cpu.push(0x40f4bf); f_0040f5b0(cpu);
  pc = 0x40f4bf; continue;
 }
 0x40f4bf => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040f4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40f4d0); }
 let mut pc: u32 = 0x40f4d0;
 loop { match pc {
 0x40f4d0 => {
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40f50d; continue; }
  pc = 0x40f4db; continue;
 }
 0x40f4db => {
  { let v: u8 = cpu.r8(0x190u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x40f4f5; continue; }
  pc = 0x40f4e5; continue;
 }
 0x40f4e5 => {
  { let v = 0x9b2290u32; cpu.push(v); }
  cpu.push(0x40f4ef); f_0040f5b0(cpu);
  { let v: u32 = cpu.r32(0x501170u32); cpu.ecx = v; }
  pc = 0x40f4f5; continue;
 }
 0x40f4f5 => {
  { let v: u8 = cpu.r8(0x190u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x40f50d; continue; }
  pc = 0x40f4ff; continue;
 }
 0x40f4ff => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x40f50d; continue; }
  pc = 0x40f503; continue;
 }
 0x40f503 => {
  { let v = 0x9b2290u32; cpu.push(v); }
  cpu.push(0x40f50d); f_0040f5b0(cpu);
  pc = 0x40f50d; continue;
 }
 0x40f50d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040f510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40f510); }
 let mut pc: u32 = 0x40f510;
 loop { match pc {
 0x40f510 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  if !cpu.sf { pc = 0x40f564; continue; }
  pc = 0x40f548; continue;
 }
 0x40f548 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40f564; continue; }
  pc = 0x40f54c; continue;
 }
 0x40f54c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40f55b; continue; }
  pc = 0x40f552; continue;
 }
 0x40f552 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40f558); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40f55b; continue;
 }
 0x40f55b => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x40f561); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40f564; continue;
 }
 0x40f564 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040f5b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40f5b0); }
 let mut pc: u32 = 0x40f5b0;
 loop { match pc {
 0x40f5b0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d11bbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x40f5d0); f_004341e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40f5f1; continue; }
  pc = 0x40f5e3; continue;
 }
 0x40f5e3 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x40f5ef); f_00435a20(cpu);
  pc = 0x40f5f3; continue;
 }
 0x40f5f1 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x40f5f3; continue;
 }
 0x40f5f3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40f603); f_00437460(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040f620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40f620); }
 let mut pc: u32 = 0x40f620;
 loop { match pc {
 0x40f620 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x40f628); f_004a1580(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x40f638; continue; }
  pc = 0x40f62f; continue;
 }
 0x40f62f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40f635); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x40f638; continue;
 }
 0x40f638 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040f640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40f640); }
 let mut pc: u32 = 0x40f640;
 loop { match pc {
 0x40f640 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x40f648); f_0049d320(cpu);
  { let v: u32 = 0x4d547cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040f660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40f660); }
 let mut pc: u32 = 0x40f660;
 loop { match pc {
 0x40f660 => {
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x40f679; continue; }
  pc = 0x40f66a; continue;
 }
 0x40f66a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.push(0x40f676); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x40f679 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040f680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40f680); }
 let mut pc: u32 = 0x40f680;
 loop { match pc {
 0x40f680 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1212u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x3f800000u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x40u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x50u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x60u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x70u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x74u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x88u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x90u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x94u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x98u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x9cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xa0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xa8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xacu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xb4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xd8u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xb8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xbcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xd0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd4u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x40f77f); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xdcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x40f79c); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xe0u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x40f7ba); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x4add40u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = 0xe4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x2u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40f7df); f_004c2140(cpu);
  { let v: u32 = 0x64u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x100u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x104u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x108u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x14u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xf0u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x10u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040f840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40f840); }
 let mut pc: u32 = 0x40f840;
 loop { match pc {
 0x40f840 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1270u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40f86c); f_0040f980(cpu);
  { let v: u32 = cpu.r32(0x100u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x3u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x40f886; continue; }
  pc = 0x40f87d; continue;
 }
 0x40f87d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40f883); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40f886; continue;
 }
 0x40f886 => {
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = 0xe4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x100u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x104u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x108u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x40f8b2); f_004c21c2(cpu);
  { let v: u32 = cpu.r32(0xe0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x40f8ec; continue; }
  pc = 0x40f8c1; continue;
 }
 0x40f8c1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x40f8e6; continue; }
  pc = 0x40f8ca; continue;
 }
 0x40f8ca => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x40f8e6; continue; }
  pc = 0x40f8ce; continue;
 }
 0x40f8ce => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40f8dd; continue; }
  pc = 0x40f8d4; continue;
 }
 0x40f8d4 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40f8da); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40f8dd; continue;
 }
 0x40f8dd => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40f8e3); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40f8e6; continue;
 }
 0x40f8e6 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xe0u32.wrapping_add(cpu.esi), v); }
  pc = 0x40f8ec; continue;
 }
 0x40f8ec => {
  { let v: u32 = cpu.r32(0xdcu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x40f925; continue; }
  pc = 0x40f8fa; continue;
 }
 0x40f8fa => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x40f91f; continue; }
  pc = 0x40f903; continue;
 }
 0x40f903 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x40f91f; continue; }
  pc = 0x40f907; continue;
 }
 0x40f907 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40f916; continue; }
  pc = 0x40f90d; continue;
 }
 0x40f90d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40f913); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40f916; continue;
 }
 0x40f916 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40f91c); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40f91f; continue;
 }
 0x40f91f => {
  { let v: u32 = cpu.ebx; cpu.w32(0xdcu32.wrapping_add(cpu.esi), v); }
  pc = 0x40f925; continue;
 }
 0x40f925 => {
  { let v: u32 = cpu.r32(0xd8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x40f962; continue; }
  pc = 0x40f937; continue;
 }
 0x40f937 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x40f95c; continue; }
  pc = 0x40f940; continue;
 }
 0x40f940 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x40f95c; continue; }
  pc = 0x40f944; continue;
 }
 0x40f944 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x40f953; continue; }
  pc = 0x40f94a; continue;
 }
 0x40f94a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40f950); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40f953; continue;
 }
 0x40f953 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x40f959); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40f95c; continue;
 }
 0x40f95c => {
  { let v: u32 = cpu.ebx; cpu.w32(0xd8u32.wrapping_add(cpu.esi), v); }
  pc = 0x40f962; continue;
 }
 0x40f962 => {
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
pub fn f_0040f980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40f980); }
 let mut pc: u32 = 0x40f980;
 loop { match pc {
 0x40f980 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x104u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40fa2e; continue; }
  pc = 0x40f992; continue;
 }
 0x40f992 => {
  { let v = cpu.ebx; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40f99d; continue; }
  pc = 0x40f995; continue;
 }
 0x40f995 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x104u32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40f9ac; continue; }
  pc = 0x40f99d; continue;
 }
 0x40f99d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40f9a9); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40f9ac; continue;
 }
 0x40f9ac => {
  { let v: u32 = cpu.r32(0x100u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ebx = v; }
  if !cpu.zf { pc = 0x40f9c9; continue; }
  pc = 0x40f9ba; continue;
 }
 0x40f9ba => {
  { let v = 0x4df3b8u32; cpu.push(v); }
  cpu.push(0x40f9c4); f_0042d2a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40fa10; continue;
 }
 0x40f9c9 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x40fa01; continue; }
  pc = 0x40f9cd; continue;
 }
 0x40f9cd => {
  { let v: u32 = cpu.r32(0x104u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x40fa01; continue; }
  pc = 0x40f9d7; continue;
 }
 0x40f9d7 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x104u32.wrapping_add(cpu.esi), v); }
  if (cpu.sf == cpu.of) { pc = 0x40fa10; continue; }
  pc = 0x40f9e7; continue;
 }
 0x40f9e7 => {
  { let v: u32 = cpu.r32(0x100u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x104u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x40f9e7; continue; }
  pc = 0x40f9ff; continue;
 }
 0x40f9ff => {
  pc = 0x40fa10; continue;
 }
 0x40fa01 => {
  { let v = 0x4df388u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x40fa0d); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x40fa10; continue;
 }
 0x40fa10 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x40fa24; continue; }
  pc = 0x40fa14; continue;
 }
 0x40fa14 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x40fa1b); f_0040fa40(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x40fa21); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40fa24; continue;
 }
 0x40fa24 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x40f995; continue; }
  pc = 0x40fa2d; continue;
 }
 0x40fa2d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x40fa2e; continue;
 }
 0x40fa2e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fa40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fa40); }
 let mut pc: u32 = 0x40fa40;
 loop { match pc {
 0x40fa40 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1288u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40fa99; continue; }
  pc = 0x40fa6d; continue;
 }
 0x40fa6d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x40fa92; continue; }
  pc = 0x40fa76; continue;
 }
 0x40fa76 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40fa92; continue; }
  pc = 0x40fa7a; continue;
 }
 0x40fa7a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40fa89; continue; }
  pc = 0x40fa80; continue;
 }
 0x40fa80 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40fa86); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40fa89; continue;
 }
 0x40fa89 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40fa8f); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40fa92; continue;
 }
 0x40fa92 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  pc = 0x40fa99; continue;
 }
 0x40fa99 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40fad2; continue; }
  pc = 0x40faa7; continue;
 }
 0x40faa7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x40facc; continue; }
  pc = 0x40fab0; continue;
 }
 0x40fab0 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x40facc; continue; }
  pc = 0x40fab4; continue;
 }
 0x40fab4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x40fac3; continue; }
  pc = 0x40faba; continue;
 }
 0x40faba => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x40fac0); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40fac3; continue;
 }
 0x40fac3 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x40fac9); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x40facc; continue;
 }
 0x40facc => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x40fad2; continue;
 }
 0x40fad2 => {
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
pub fn f_0040faf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40faf0); }
 let mut pc: u32 = 0x40faf0;
 loop { match pc {
 0x40faf0 => {
  cpu.push(0x40faf5); f_0040fb00(cpu);
  pc = 0x40fb30; continue;
 }
 0x40fb30 => {
  { let v = 0x40fb40u32; cpu.push(v); }
  cpu.push(0x40fb3a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fb00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fb00); }
 let mut pc: u32 = 0x40fb00;
 loop { match pc {
 0x40fb00 => {
  { let v = 0x4dffa0u32; cpu.push(v); }
  { let v = 0x4dff84u32; cpu.push(v); }
  { let v = 0x4dff80u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4dff78u32; cpu.push(v); }
  { let v: u32 = 0x501548u32; cpu.ecx = v; }
  cpu.push(0x40fb20); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fb40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fb40); }
 let mut pc: u32 = 0x40fb40;
 loop { match pc {
 0x40fb40 => {
  { let v: u32 = 0x501548u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fb50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fb50); }
 let mut pc: u32 = 0x40fb50;
 loop { match pc {
 0x40fb50 => {
  cpu.push(0x40fb55); f_0040fb60(cpu);
  pc = 0x40fb90; continue;
 }
 0x40fb90 => {
  { let v = 0x40fba0u32; cpu.push(v); }
  cpu.push(0x40fb9a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fb60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fb60); }
 let mut pc: u32 = 0x40fb60;
 loop { match pc {
 0x40fb60 => {
  { let v = 0x4dffccu32; cpu.push(v); }
  { let v = 0x4de7acu32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4dffc0u32; cpu.push(v); }
  { let v: u32 = 0x501818u32; cpu.ecx = v; }
  cpu.push(0x40fb80); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fba0); }
 let mut pc: u32 = 0x40fba0;
 loop { match pc {
 0x40fba0 => {
  { let v: u32 = 0x501818u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fbb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fbb0); }
 let mut pc: u32 = 0x40fbb0;
 loop { match pc {
 0x40fbb0 => {
  cpu.push(0x40fbb5); f_0040fbc0(cpu);
  pc = 0x40fbf0; continue;
 }
 0x40fbf0 => {
  { let v = 0x40fc00u32; cpu.push(v); }
  cpu.push(0x40fbfa); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fbc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fbc0); }
 let mut pc: u32 = 0x40fbc0;
 loop { match pc {
 0x40fbc0 => {
  { let v = 0x4dfff0u32; cpu.push(v); }
  { let v = 0x4de7f4u32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4dffe4u32; cpu.push(v); }
  { let v: u32 = 0x501278u32; cpu.ecx = v; }
  cpu.push(0x40fbe0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fc00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fc00); }
 let mut pc: u32 = 0x40fc00;
 loop { match pc {
 0x40fc00 => {
  { let v: u32 = 0x501278u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fc10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fc10); }
 let mut pc: u32 = 0x40fc10;
 loop { match pc {
 0x40fc10 => {
  cpu.push(0x40fc15); f_0040fc20(cpu);
  pc = 0x40fc50; continue;
 }
 0x40fc50 => {
  { let v = 0x40fc60u32; cpu.push(v); }
  cpu.push(0x40fc5a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fc20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fc20); }
 let mut pc: u32 = 0x40fc20;
 loop { match pc {
 0x40fc20 => {
  { let v = 0x4e002cu32; cpu.push(v); }
  { let v = 0x4e001cu32; cpu.push(v); }
  { let v = 0x4e0018u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0008u32; cpu.push(v); }
  { let v: u32 = 0x5018b8u32; cpu.ecx = v; }
  cpu.push(0x40fc40); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fc60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fc60); }
 let mut pc: u32 = 0x40fc60;
 loop { match pc {
 0x40fc60 => {
  { let v: u32 = 0x5018b8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fc70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fc70); }
 let mut pc: u32 = 0x40fc70;
 loop { match pc {
 0x40fc70 => {
  cpu.push(0x40fc75); f_0040fc80(cpu);
  pc = 0x40fcb0; continue;
 }
 0x40fcb0 => {
  { let v = 0x40fcc0u32; cpu.push(v); }
  cpu.push(0x40fcba); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fc80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fc80); }
 let mut pc: u32 = 0x40fc80;
 loop { match pc {
 0x40fc80 => {
  { let v = 0x4e0068u32; cpu.push(v); }
  { let v = 0x4de7acu32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0054u32; cpu.push(v); }
  { let v: u32 = 0x5016d8u32; cpu.ecx = v; }
  cpu.push(0x40fca0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fcc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fcc0); }
 let mut pc: u32 = 0x40fcc0;
 loop { match pc {
 0x40fcc0 => {
  { let v: u32 = 0x5016d8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fcd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fcd0); }
 let mut pc: u32 = 0x40fcd0;
 loop { match pc {
 0x40fcd0 => {
  cpu.push(0x40fcd5); f_0040fce0(cpu);
  pc = 0x40fd10; continue;
 }
 0x40fd10 => {
  { let v = 0x40fd20u32; cpu.push(v); }
  cpu.push(0x40fd1a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fce0); }
 let mut pc: u32 = 0x40fce0;
 loop { match pc {
 0x40fce0 => {
  { let v = 0x4e0098u32; cpu.push(v); }
  { let v = 0x4de7f4u32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0084u32; cpu.push(v); }
  { let v: u32 = 0x501958u32; cpu.ecx = v; }
  cpu.push(0x40fd00); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fd20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fd20); }
 let mut pc: u32 = 0x40fd20;
 loop { match pc {
 0x40fd20 => {
  { let v: u32 = 0x501958u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fd30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fd30); }
 let mut pc: u32 = 0x40fd30;
 loop { match pc {
 0x40fd30 => {
  cpu.push(0x40fd35); f_0040fd40(cpu);
  pc = 0x40fd70; continue;
 }
 0x40fd70 => {
  { let v = 0x40fd80u32; cpu.push(v); }
  cpu.push(0x40fd7a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fd40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fd40); }
 let mut pc: u32 = 0x40fd40;
 loop { match pc {
 0x40fd40 => {
  { let v = 0x4e00ccu32; cpu.push(v); }
  { let v = 0x4de7acu32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e00b4u32; cpu.push(v); }
  { let v: u32 = 0x5019a8u32; cpu.ecx = v; }
  cpu.push(0x40fd60); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fd80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fd80); }
 let mut pc: u32 = 0x40fd80;
 loop { match pc {
 0x40fd80 => {
  { let v: u32 = 0x5019a8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fd90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fd90); }
 let mut pc: u32 = 0x40fd90;
 loop { match pc {
 0x40fd90 => {
  cpu.push(0x40fd95); f_0040fda0(cpu);
  pc = 0x40fdd0; continue;
 }
 0x40fdd0 => {
  { let v = 0x40fde0u32; cpu.push(v); }
  cpu.push(0x40fdda); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fda0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fda0); }
 let mut pc: u32 = 0x40fda0;
 loop { match pc {
 0x40fda0 => {
  { let v = 0x4e0104u32; cpu.push(v); }
  { let v = 0x4de7f4u32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e00ecu32; cpu.push(v); }
  { let v: u32 = 0x501778u32; cpu.ecx = v; }
  cpu.push(0x40fdc0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fde0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fde0); }
 let mut pc: u32 = 0x40fde0;
 loop { match pc {
 0x40fde0 => {
  { let v: u32 = 0x501778u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fdf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fdf0); }
 let mut pc: u32 = 0x40fdf0;
 loop { match pc {
 0x40fdf0 => {
  cpu.push(0x40fdf5); f_0040fe00(cpu);
  pc = 0x40fe30; continue;
 }
 0x40fe30 => {
  { let v = 0x40fe40u32; cpu.push(v); }
  cpu.push(0x40fe3a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fe00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fe00); }
 let mut pc: u32 = 0x40fe00;
 loop { match pc {
 0x40fe00 => {
  { let v = 0x4e013cu32; cpu.push(v); }
  { let v = 0x4de7acu32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0124u32; cpu.push(v); }
  { let v: u32 = 0x5015e8u32; cpu.ecx = v; }
  cpu.push(0x40fe20); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fe40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fe40); }
 let mut pc: u32 = 0x40fe40;
 loop { match pc {
 0x40fe40 => {
  { let v: u32 = 0x5015e8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fe50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fe50); }
 let mut pc: u32 = 0x40fe50;
 loop { match pc {
 0x40fe50 => {
  cpu.push(0x40fe55); f_0040fe60(cpu);
  pc = 0x40fe90; continue;
 }
 0x40fe90 => {
  { let v = 0x40fea0u32; cpu.push(v); }
  cpu.push(0x40fe9a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fe60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fe60); }
 let mut pc: u32 = 0x40fe60;
 loop { match pc {
 0x40fe60 => {
  { let v = 0x4e0174u32; cpu.push(v); }
  { let v = 0x4de7f4u32; cpu.push(v); }
  { let v = 0x4de7a8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e015cu32; cpu.push(v); }
  { let v: u32 = 0x5017c8u32; cpu.ecx = v; }
  cpu.push(0x40fe80); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fea0); }
 let mut pc: u32 = 0x40fea0;
 loop { match pc {
 0x40fea0 => {
  { let v: u32 = 0x5017c8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040feb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40feb0); }
 let mut pc: u32 = 0x40feb0;
 loop { match pc {
 0x40feb0 => {
  cpu.push(0x40feb5); f_0040fec0(cpu);
  pc = 0x40fef0; continue;
 }
 0x40fef0 => {
  { let v = 0x40ff00u32; cpu.push(v); }
  cpu.push(0x40fefa); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040fec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40fec0); }
 let mut pc: u32 = 0x40fec0;
 loop { match pc {
 0x40fec0 => {
  { let v = 0x4e01b8u32; cpu.push(v); }
  { let v = 0x4e01a8u32; cpu.push(v); }
  { let v = 0x4e01a4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0198u32; cpu.push(v); }
  { let v: u32 = 0x5014a8u32; cpu.ecx = v; }
  cpu.push(0x40fee0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ff00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ff00); }
 let mut pc: u32 = 0x40ff00;
 loop { match pc {
 0x40ff00 => {
  { let v: u32 = 0x5014a8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ff10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ff10); }
 let mut pc: u32 = 0x40ff10;
 loop { match pc {
 0x40ff10 => {
  cpu.push(0x40ff15); f_0040ff20(cpu);
  pc = 0x40ff50; continue;
 }
 0x40ff50 => {
  { let v = 0x40ff60u32; cpu.push(v); }
  cpu.push(0x40ff5a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ff20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ff20); }
 let mut pc: u32 = 0x40ff20;
 loop { match pc {
 0x40ff20 => {
  { let v = 0x4e0210u32; cpu.push(v); }
  { let v = 0x4e01f0u32; cpu.push(v); }
  { let v = 0x4e01e8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e01e0u32; cpu.push(v); }
  { let v: u32 = 0x501638u32; cpu.ecx = v; }
  cpu.push(0x40ff40); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ff60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ff60); }
 let mut pc: u32 = 0x40ff60;
 loop { match pc {
 0x40ff60 => {
  { let v: u32 = 0x501638u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ff70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ff70); }
 let mut pc: u32 = 0x40ff70;
 loop { match pc {
 0x40ff70 => {
  cpu.push(0x40ff75); f_0040ff80(cpu);
  pc = 0x40ffb0; continue;
 }
 0x40ffb0 => {
  { let v = 0x40ffc0u32; cpu.push(v); }
  cpu.push(0x40ffba); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ff80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ff80); }
 let mut pc: u32 = 0x40ff80;
 loop { match pc {
 0x40ff80 => {
  { let v = 0x4e0254u32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0234u32; cpu.push(v); }
  { let v: u32 = 0x501868u32; cpu.ecx = v; }
  cpu.push(0x40ffa0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ffc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ffc0); }
 let mut pc: u32 = 0x40ffc0;
 loop { match pc {
 0x40ffc0 => {
  { let v: u32 = 0x501868u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ffd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ffd0); }
 let mut pc: u32 = 0x40ffd0;
 loop { match pc {
 0x40ffd0 => {
  cpu.push(0x40ffd5); f_0040ffe0(cpu);
  pc = 0x410010; continue;
 }
 0x410010 => {
  { let v = 0x410020u32; cpu.push(v); }
  cpu.push(0x41001a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0040ffe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x40ffe0); }
 let mut pc: u32 = 0x40ffe0;
 loop { match pc {
 0x40ffe0 => {
  { let v = 0x4e0294u32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e027cu32; cpu.push(v); }
  { let v: u32 = 0x501458u32; cpu.ecx = v; }
  cpu.push(0x410000); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410020); }
 let mut pc: u32 = 0x410020;
 loop { match pc {
 0x410020 => {
  { let v: u32 = 0x501458u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410030); }
 let mut pc: u32 = 0x410030;
 loop { match pc {
 0x410030 => {
  cpu.push(0x410035); f_00410040(cpu);
  pc = 0x410070; continue;
 }
 0x410070 => {
  { let v = 0x410080u32; cpu.push(v); }
  cpu.push(0x41007a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410040); }
 let mut pc: u32 = 0x410040;
 loop { match pc {
 0x410040 => {
  { let v = 0x4e02d4u32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e02bcu32; cpu.push(v); }
  { let v: u32 = 0x5011a0u32; cpu.ecx = v; }
  cpu.push(0x410060); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410080); }
 let mut pc: u32 = 0x410080;
 loop { match pc {
 0x410080 => {
  { let v: u32 = 0x5011a0u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410090); }
 let mut pc: u32 = 0x410090;
 loop { match pc {
 0x410090 => {
  cpu.push(0x410095); f_004100a0(cpu);
  pc = 0x4100d0; continue;
 }
 0x4100d0 => {
  { let v = 0x4100e0u32; cpu.push(v); }
  cpu.push(0x4100da); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004100a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4100a0); }
 let mut pc: u32 = 0x4100a0;
 loop { match pc {
 0x4100a0 => {
  { let v = 0x4e0320u32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0308u32; cpu.push(v); }
  { let v: u32 = 0x501368u32; cpu.ecx = v; }
  cpu.push(0x4100c0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004100e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4100e0); }
 let mut pc: u32 = 0x4100e0;
 loop { match pc {
 0x4100e0 => {
  { let v: u32 = 0x501368u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004100f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4100f0); }
 let mut pc: u32 = 0x4100f0;
 loop { match pc {
 0x4100f0 => {
  cpu.push(0x4100f5); f_00410100(cpu);
  pc = 0x410130; continue;
 }
 0x410130 => {
  { let v = 0x410140u32; cpu.push(v); }
  cpu.push(0x41013a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410100); }
 let mut pc: u32 = 0x410100;
 loop { match pc {
 0x410100 => {
  { let v = 0x4e036cu32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0354u32; cpu.push(v); }
  { let v: u32 = 0x501318u32; cpu.ecx = v; }
  cpu.push(0x410120); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410140); }
 let mut pc: u32 = 0x410140;
 loop { match pc {
 0x410140 => {
  { let v: u32 = 0x501318u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410150); }
 let mut pc: u32 = 0x410150;
 loop { match pc {
 0x410150 => {
  cpu.push(0x410155); f_00410160(cpu);
  pc = 0x410190; continue;
 }
 0x410190 => {
  { let v = 0x4101a0u32; cpu.push(v); }
  cpu.push(0x41019a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410160); }
 let mut pc: u32 = 0x410160;
 loop { match pc {
 0x410160 => {
  { let v = 0x4e03b4u32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e039cu32; cpu.push(v); }
  { let v: u32 = 0x501908u32; cpu.ecx = v; }
  cpu.push(0x410180); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004101a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4101a0); }
 let mut pc: u32 = 0x4101a0;
 loop { match pc {
 0x4101a0 => {
  { let v: u32 = 0x501908u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004101b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4101b0); }
 let mut pc: u32 = 0x4101b0;
 loop { match pc {
 0x4101b0 => {
  cpu.push(0x4101b5); f_004101c0(cpu);
  pc = 0x4101f0; continue;
 }
 0x4101f0 => {
  { let v = 0x410200u32; cpu.push(v); }
  cpu.push(0x4101fa); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004101c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4101c0); }
 let mut pc: u32 = 0x4101c0;
 loop { match pc {
 0x4101c0 => {
  { let v = 0x4e03f8u32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e03e4u32; cpu.push(v); }
  { let v: u32 = 0x501728u32; cpu.ecx = v; }
  cpu.push(0x4101e0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410200); }
 let mut pc: u32 = 0x410200;
 loop { match pc {
 0x410200 => {
  { let v: u32 = 0x501728u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410210); }
 let mut pc: u32 = 0x410210;
 loop { match pc {
 0x410210 => {
  cpu.push(0x410215); f_00410220(cpu);
  pc = 0x410250; continue;
 }
 0x410250 => {
  { let v = 0x410260u32; cpu.push(v); }
  cpu.push(0x41025a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410220); }
 let mut pc: u32 = 0x410220;
 loop { match pc {
 0x410220 => {
  { let v = 0x4e0440u32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0424u32; cpu.push(v); }
  { let v: u32 = 0x501228u32; cpu.ecx = v; }
  cpu.push(0x410240); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410260); }
 let mut pc: u32 = 0x410260;
 loop { match pc {
 0x410260 => {
  { let v: u32 = 0x501228u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410270); }
 let mut pc: u32 = 0x410270;
 loop { match pc {
 0x410270 => {
  cpu.push(0x410275); f_00410280(cpu);
  pc = 0x4102b0; continue;
 }
 0x4102b0 => {
  { let v = 0x4102c0u32; cpu.push(v); }
  cpu.push(0x4102ba); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410280); }
 let mut pc: u32 = 0x410280;
 loop { match pc {
 0x410280 => {
  { let v = 0x4e0490u32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0474u32; cpu.push(v); }
  { let v: u32 = 0x5013b8u32; cpu.ecx = v; }
  cpu.push(0x4102a0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004102c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4102c0); }
 let mut pc: u32 = 0x4102c0;
 loop { match pc {
 0x4102c0 => {
  { let v: u32 = 0x5013b8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004102d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4102d0); }
 let mut pc: u32 = 0x4102d0;
 loop { match pc {
 0x4102d0 => {
  cpu.push(0x4102d5); f_004102e0(cpu);
  pc = 0x410310; continue;
 }
 0x410310 => {
  { let v = 0x410320u32; cpu.push(v); }
  cpu.push(0x41031a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004102e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4102e0); }
 let mut pc: u32 = 0x4102e0;
 loop { match pc {
 0x4102e0 => {
  { let v = 0x4e04dcu32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e04c4u32; cpu.push(v); }
  { let v: u32 = 0x501598u32; cpu.ecx = v; }
  cpu.push(0x410300); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410320); }
 let mut pc: u32 = 0x410320;
 loop { match pc {
 0x410320 => {
  { let v: u32 = 0x501598u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410330); }
 let mut pc: u32 = 0x410330;
 loop { match pc {
 0x410330 => {
  cpu.push(0x410335); f_00410340(cpu);
  pc = 0x410370; continue;
 }
 0x410370 => {
  { let v = 0x410380u32; cpu.push(v); }
  cpu.push(0x41037a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410340); }
 let mut pc: u32 = 0x410340;
 loop { match pc {
 0x410340 => {
  { let v = 0x4e0528u32; cpu.push(v); }
  { let v = 0x4e024cu32; cpu.push(v); }
  { let v = 0x4df144u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0510u32; cpu.push(v); }
  { let v: u32 = 0x501408u32; cpu.ecx = v; }
  cpu.push(0x410360); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410380); }
 let mut pc: u32 = 0x410380;
 loop { match pc {
 0x410380 => {
  { let v: u32 = 0x501408u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410390); }
 let mut pc: u32 = 0x410390;
 loop { match pc {
 0x410390 => {
  cpu.push(0x410395); f_004103a0(cpu);
  pc = 0x4103d0; continue;
 }
 0x4103d0 => {
  { let v = 0x4103e0u32; cpu.push(v); }
  cpu.push(0x4103da); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004103a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4103a0); }
 let mut pc: u32 = 0x4103a0;
 loop { match pc {
 0x4103a0 => {
  { let v = 0x4e0568u32; cpu.push(v); }
  { let v = 0x4de6b8u32; cpu.push(v); }
  { let v = 0x4de6b4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e055cu32; cpu.push(v); }
  { let v: u32 = 0x501688u32; cpu.ecx = v; }
  cpu.push(0x4103c0); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004103e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4103e0); }
 let mut pc: u32 = 0x4103e0;
 loop { match pc {
 0x4103e0 => {
  { let v: u32 = 0x501688u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004103f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4103f0); }
 let mut pc: u32 = 0x4103f0;
 loop { match pc {
 0x4103f0 => {
  cpu.push(0x4103f5); f_00410400(cpu);
  pc = 0x410430; continue;
 }
 0x410430 => {
  { let v = 0x410440u32; cpu.push(v); }
  cpu.push(0x41043a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410400); }
 let mut pc: u32 = 0x410400;
 loop { match pc {
 0x410400 => {
  { let v = 0x4e05b8u32; cpu.push(v); }
  { let v = 0x4de6b8u32; cpu.push(v); }
  { let v = 0x4de6b4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e05acu32; cpu.push(v); }
  { let v: u32 = 0x5014f8u32; cpu.ecx = v; }
  cpu.push(0x410420); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410440); }
 let mut pc: u32 = 0x410440;
 loop { match pc {
 0x410440 => {
  { let v: u32 = 0x5014f8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410450); }
 let mut pc: u32 = 0x410450;
 loop { match pc {
 0x410450 => {
  cpu.push(0x410455); f_00410460(cpu);
  pc = 0x410490; continue;
 }
 0x410490 => {
  { let v = 0x4104a0u32; cpu.push(v); }
  cpu.push(0x41049a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410460); }
 let mut pc: u32 = 0x410460;
 loop { match pc {
 0x410460 => {
  { let v = 0x4e0604u32; cpu.push(v); }
  { let v = 0x4de6b8u32; cpu.push(v); }
  { let v = 0x4de6b4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e05f8u32; cpu.push(v); }
  { let v: u32 = 0x5012c8u32; cpu.ecx = v; }
  cpu.push(0x410480); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004104a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4104a0); }
 let mut pc: u32 = 0x4104a0;
 loop { match pc {
 0x4104a0 => {
  { let v: u32 = 0x5012c8u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004104b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4104b0); }
 let mut pc: u32 = 0x4104b0;
 loop { match pc {
 0x4104b0 => {
  cpu.push(0x4104b5); f_004104c0(cpu);
  pc = 0x4104f0; continue;
 }
 0x4104f0 => {
  { let v = 0x410500u32; cpu.push(v); }
  cpu.push(0x4104fa); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004104c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4104c0); }
 let mut pc: u32 = 0x4104c0;
 loop { match pc {
 0x4104c0 => {
  { let v = 0xcu32; cpu.push(v); }
  { let v = 0x410520u32; cpu.push(v); }
  { let v = 0x4dfea0u32; cpu.push(v); }
  { let v = 0x4df1c8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e0640u32; cpu.push(v); }
  { let v: u32 = 0x5011f8u32; cpu.ecx = v; }
  cpu.push(0x4104e2); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410500); }
 let mut pc: u32 = 0x410500;
 loop { match pc {
 0x410500 => {
  { let v: u8 = cpu.r8(0x5011f0u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41051e; continue; }
  pc = 0x41050c; continue;
 }
 0x41050c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x5011f0u32, v); }
  { let v: u32 = 0x5011f8u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x41051e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4243d0 => {
  { let v: u32 = cpu.r32(0x504248u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x4243dc; continue;
 }
 0x4243dc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x424401; continue;
 }
 0x424401 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x424413; continue; }
  pc = 0x424406; continue;
 }
 0x424406 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  pc = 0x424413; continue;
 }
 0x424413 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x424401; continue; }
  pc = 0x42441a; continue;
 }
 0x42441a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x424431; continue; }
  pc = 0x424421; continue;
 }
 0x424421 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x424427); f_004c2085(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x424431; continue;
 }
 0x424431 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410520); }
 let mut pc: u32 = 0x410520;
 loop { match pc {
 0x410520 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d12abu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x41053e); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x410560; continue; }
  pc = 0x410551; continue;
 }
 0x410551 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x410558); f_004247f0(cpu);
  { let v: u32 = 0x4d54bcu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x410560; continue;
 }
 0x410560 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410570); }
 let mut pc: u32 = 0x410570;
 loop { match pc {
 0x410570 => {
  { let v: u32 = 0x5011f8u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410580); }
 let mut pc: u32 = 0x410580;
 loop { match pc {
 0x410580 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d12c8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4105d7; continue; }
  pc = 0x4105ad; continue;
 }
 0x4105ad => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4105d7; continue; }
  pc = 0x4105b9; continue;
 }
 0x4105b9 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4105cb; continue; }
  pc = 0x4105bd; continue;
 }
 0x4105bd => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4105c8); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4105cb; continue;
 }
 0x4105cb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4105d3); f_004339b0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x4105ed; continue;
 }
 0x4105d7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4105e4); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  pc = 0x4105ed; continue;
 }
 0x4105ed => {
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.sf { pc = 0x410815; continue; }
  pc = 0x4105f8; continue;
 }
 0x4105f8 => {
  { cpu.sub32(cpu.ebp, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x410815; continue; }
  pc = 0x410601; continue;
 }
 0x410601 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x410636; continue; }
  pc = 0x410608; continue;
 }
 0x410608 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x410636; continue; }
  pc = 0x410614; continue;
 }
 0x410614 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x410627; continue; }
  pc = 0x410618; continue;
 }
 0x410618 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410624); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410627; continue;
 }
 0x410627 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x410632); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x41064b; continue;
 }
 0x410636 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x410643); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x41064b; continue;
 }
 0x41064b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0xe4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebp.wrapping_mul(4)); cpu.ebp = v; }
  if !cpu.zf { pc = 0x41067a; continue; }
  pc = 0x41065d; continue;
 }
 0x41065d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x410667); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x41071a; continue;
 }
 0x41067a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4106d2; continue; }
  pc = 0x410681; continue;
 }
 0x410681 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x41071a; continue; }
  pc = 0x410689; continue;
 }
 0x410689 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x410690); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x4106d2; continue; }
  pc = 0x410699; continue;
 }
 0x410699 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4106d2; continue; }
  pc = 0x4106a2; continue;
 }
 0x4106a2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4106c1; continue; }
  pc = 0x4106ae; continue;
 }
 0x4106ae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4106ae; continue; }
  pc = 0x4106bf; continue;
 }
 0x4106bf => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4106c1; continue;
 }
 0x4106c1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x41071a; continue;
 }
 0x4106d2 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4106ec); f_00441d00(cpu);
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
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x41071a; continue;
 }
 0x41071a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x410815; continue; }
  pc = 0x410725; continue;
 }
 0x410725 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x410815; continue; }
  pc = 0x41072f; continue;
 }
 0x41072f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x41075d; continue; }
  pc = 0x41073b; continue;
 }
 0x41073b => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41074e; continue; }
  pc = 0x41073f; continue;
 }
 0x41073f => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41074b); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41074e; continue;
 }
 0x41074e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x410759); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x410771; continue;
 }
 0x41075d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x410769); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x410771; continue;
 }
 0x410771 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4107c2; continue; }
  pc = 0x410779; continue;
 }
 0x410779 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x410796); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x4107df; continue;
 }
 0x4107c2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4107cf); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x4107df; continue;
 }
 0x4107df => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x4107f2); f_00499090(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xf0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x410815); f_0049a0c0(cpu);
  pc = 0x410815; continue;
 }
 0x410815 => {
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
pub fn f_00410830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410830); }
 let mut pc: u32 = 0x410830;
 loop { match pc {
 0x410830 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x41086b; continue; }
  pc = 0x410846; continue;
 }
 0x410846 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x41086b; continue; }
  pc = 0x41084d; continue;
 }
 0x41084d => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x41085f; continue; }
  pc = 0x410851; continue;
 }
 0x410851 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x41085c); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41085f; continue;
 }
 0x41085f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x410867); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x41087f; continue;
 }
 0x41086b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x410877); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x41087f; continue;
 }
 0x41087f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xd8u32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4108a8; continue; }
  pc = 0x41088c; continue;
 }
 0x41088c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x410895); f_00441d00(cpu);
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
 0x4108a8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x410903; continue; }
  pc = 0x4108ae; continue;
 }
 0x4108ae => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x410943; continue; }
  pc = 0x4108b6; continue;
 }
 0x4108b6 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x4108bd); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x410903; continue; }
  pc = 0x4108c5; continue;
 }
 0x4108c5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x410903; continue; }
  pc = 0x4108ce; continue;
 }
 0x4108ce => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x4108ea; continue; }
  pc = 0x4108da; continue;
 }
 0x4108da => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4108da; continue; }
  pc = 0x4108ea; continue;
 }
 0x4108ea => {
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
 0x410903 => {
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
  cpu.push(0x41091d); f_00441d00(cpu);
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
  pc = 0x410943; continue;
 }
 0x410943 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410950); }
 let mut pc: u32 = 0x410950;
 loop { match pc {
 0x410950 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x41098b; continue; }
  pc = 0x410966; continue;
 }
 0x410966 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x41098b; continue; }
  pc = 0x41096d; continue;
 }
 0x41096d => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x41097f; continue; }
  pc = 0x410971; continue;
 }
 0x410971 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x41097c); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41097f; continue;
 }
 0x41097f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x410987); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x41099f; continue;
 }
 0x41098b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x410997); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x41099f; continue;
 }
 0x41099f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xdcu32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4109c8; continue; }
  pc = 0x4109ac; continue;
 }
 0x4109ac => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x4109b5); f_00441d00(cpu);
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
 0x4109c8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x410a23; continue; }
  pc = 0x4109ce; continue;
 }
 0x4109ce => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x410a63; continue; }
  pc = 0x4109d6; continue;
 }
 0x4109d6 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x4109dd); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x410a23; continue; }
  pc = 0x4109e5; continue;
 }
 0x4109e5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x410a23; continue; }
  pc = 0x4109ee; continue;
 }
 0x4109ee => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x410a0a; continue; }
  pc = 0x4109fa; continue;
 }
 0x4109fa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4109fa; continue; }
  pc = 0x410a0a; continue;
 }
 0x410a0a => {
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
 0x410a23 => {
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
  cpu.push(0x410a3d); f_00441d00(cpu);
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
  pc = 0x410a63; continue;
 }
 0x410a63 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410a70); }
 let mut pc: u32 = 0x410a70;
 loop { match pc {
 0x410a70 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x410aab; continue; }
  pc = 0x410a86; continue;
 }
 0x410a86 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x410aab; continue; }
  pc = 0x410a8d; continue;
 }
 0x410a8d => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x410a9f; continue; }
  pc = 0x410a91; continue;
 }
 0x410a91 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x410a9c); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410a9f; continue;
 }
 0x410a9f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x410aa7); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x410abf; continue;
 }
 0x410aab => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x410ab7); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x410abf; continue;
 }
 0x410abf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xe0u32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x410ae8; continue; }
  pc = 0x410acc; continue;
 }
 0x410acc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x410ad5); f_00441d00(cpu);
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
 0x410ae8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x410b43; continue; }
  pc = 0x410aee; continue;
 }
 0x410aee => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x410b83; continue; }
  pc = 0x410af6; continue;
 }
 0x410af6 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x410afd); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x410b43; continue; }
  pc = 0x410b05; continue;
 }
 0x410b05 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x410b43; continue; }
  pc = 0x410b0e; continue;
 }
 0x410b0e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x410b2a; continue; }
  pc = 0x410b1a; continue;
 }
 0x410b1a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x410b1a; continue; }
  pc = 0x410b2a; continue;
 }
 0x410b2a => {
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
 0x410b43 => {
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
  cpu.push(0x410b5d); f_00441d00(cpu);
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
  pc = 0x410b83; continue;
 }
 0x410b83 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410b90); }
 let mut pc: u32 = 0x410b90;
 loop { match pc {
 0x410b90 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410bc6; continue; }
  pc = 0x410ba0; continue;
 }
 0x410ba0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x410bc6; continue; }
  pc = 0x410ba8; continue;
 }
 0x410ba8 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x410bbc; continue; }
  pc = 0x410bad; continue;
 }
 0x410bad => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410bb9); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410bbc; continue;
 }
 0x410bbc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410bc4); f_00433a10(cpu);
  pc = 0x410bdc; continue;
 }
 0x410bc6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410bd3); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x410bdc; continue;
 }
 0x410bdc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xb8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410c18; continue; }
  pc = 0x410bf1; continue;
 }
 0x410bf1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x410c18; continue; }
  pc = 0x410bf8; continue;
 }
 0x410bf8 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x410c0b; continue; }
  pc = 0x410bfc; continue;
 }
 0x410bfc => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410c08); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410c0b; continue;
 }
 0x410c0b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x410c16); f_00433a10(cpu);
  pc = 0x410c2d; continue;
 }
 0x410c18 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410c24); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x410c2d; continue;
 }
 0x410c2d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xbcu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410c69; continue; }
  pc = 0x410c42; continue;
 }
 0x410c42 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x410c69; continue; }
  pc = 0x410c49; continue;
 }
 0x410c49 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x410c5c; continue; }
  pc = 0x410c4d; continue;
 }
 0x410c4d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410c59); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410c5c; continue;
 }
 0x410c5c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x410c67); f_00433a10(cpu);
  pc = 0x410c7e; continue;
 }
 0x410c69 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410c75); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x410c7e; continue;
 }
 0x410c7e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xc0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410cc7; continue; }
  pc = 0x410c93; continue;
 }
 0x410c93 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x410cc7; continue; }
  pc = 0x410c9a; continue;
 }
 0x410c9a => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x410cad; continue; }
  pc = 0x410c9e; continue;
 }
 0x410c9e => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410caa); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410cad; continue;
 }
 0x410cad => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x410cb8); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0xc4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x410cc7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410cd3); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0xc4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410cf0); }
 let mut pc: u32 = 0x410cf0;
 loop { match pc {
 0x410cf0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410d26; continue; }
  pc = 0x410d00; continue;
 }
 0x410d00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x410d26; continue; }
  pc = 0x410d08; continue;
 }
 0x410d08 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x410d1c; continue; }
  pc = 0x410d0d; continue;
 }
 0x410d0d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410d19); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410d1c; continue;
 }
 0x410d1c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410d24); f_00433a10(cpu);
  pc = 0x410d3c; continue;
 }
 0x410d26 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410d33); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x410d3c; continue;
 }
 0x410d3c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xc8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410d78; continue; }
  pc = 0x410d51; continue;
 }
 0x410d51 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x410d78; continue; }
  pc = 0x410d58; continue;
 }
 0x410d58 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x410d6b; continue; }
  pc = 0x410d5c; continue;
 }
 0x410d5c => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410d68); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410d6b; continue;
 }
 0x410d6b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x410d76); f_00433a10(cpu);
  pc = 0x410d8d; continue;
 }
 0x410d78 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410d84); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x410d8d; continue;
 }
 0x410d8d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xccu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410dc9; continue; }
  pc = 0x410da2; continue;
 }
 0x410da2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x410dc9; continue; }
  pc = 0x410da9; continue;
 }
 0x410da9 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x410dbc; continue; }
  pc = 0x410dad; continue;
 }
 0x410dad => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410db9); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410dbc; continue;
 }
 0x410dbc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x410dc7); f_00433a10(cpu);
  pc = 0x410dde; continue;
 }
 0x410dc9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410dd5); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x410dde; continue;
 }
 0x410dde => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xd0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410e27; continue; }
  pc = 0x410df3; continue;
 }
 0x410df3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x410e27; continue; }
  pc = 0x410dfa; continue;
 }
 0x410dfa => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x410e0d; continue; }
  pc = 0x410dfe; continue;
 }
 0x410dfe => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410e0a); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410e0d; continue;
 }
 0x410e0d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x410e18); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0xd4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x410e27 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410e33); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0xd4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410e50); }
 let mut pc: u32 = 0x410e50;
 loop { match pc {
 0x410e50 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410e86; continue; }
  pc = 0x410e60; continue;
 }
 0x410e60 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x410e86; continue; }
  pc = 0x410e68; continue;
 }
 0x410e68 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x410e7c; continue; }
  pc = 0x410e6d; continue;
 }
 0x410e6d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410e79); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410e7c; continue;
 }
 0x410e7c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410e84); f_00433a10(cpu);
  pc = 0x410e9c; continue;
 }
 0x410e86 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410e93); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x410e9c; continue;
 }
 0x410e9c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410ed5; continue; }
  pc = 0x410eae; continue;
 }
 0x410eae => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x410ed5; continue; }
  pc = 0x410eb5; continue;
 }
 0x410eb5 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x410ec8; continue; }
  pc = 0x410eb9; continue;
 }
 0x410eb9 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410ec5); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410ec8; continue;
 }
 0x410ec8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x410ed3); f_00433a10(cpu);
  pc = 0x410eea; continue;
 }
 0x410ed5 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410ee1); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x410eea; continue;
 }
 0x410eea => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410f23; continue; }
  pc = 0x410efc; continue;
 }
 0x410efc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x410f23; continue; }
  pc = 0x410f03; continue;
 }
 0x410f03 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x410f16; continue; }
  pc = 0x410f07; continue;
 }
 0x410f07 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410f13); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410f16; continue;
 }
 0x410f16 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x410f21); f_00433a10(cpu);
  pc = 0x410f38; continue;
 }
 0x410f23 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410f2f); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x410f38; continue;
 }
 0x410f38 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410f7b; continue; }
  pc = 0x410f4a; continue;
 }
 0x410f4a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x410f7b; continue; }
  pc = 0x410f51; continue;
 }
 0x410f51 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x410f64; continue; }
  pc = 0x410f55; continue;
 }
 0x410f55 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410f61); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410f64; continue;
 }
 0x410f64 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x410f6f); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x410f7b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410f87); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00410fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x410fa0); }
 let mut pc: u32 = 0x410fa0;
 loop { match pc {
 0x410fa0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x410fd6; continue; }
  pc = 0x410fb0; continue;
 }
 0x410fb0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x410fd6; continue; }
  pc = 0x410fb8; continue;
 }
 0x410fb8 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x410fcc; continue; }
  pc = 0x410fbd; continue;
 }
 0x410fbd => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x410fc9); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x410fcc; continue;
 }
 0x410fcc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410fd4); f_00433a10(cpu);
  pc = 0x410fec; continue;
 }
 0x410fd6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x410fe3); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x410fec; continue;
 }
 0x410fec => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411025; continue; }
  pc = 0x410ffe; continue;
 }
 0x410ffe => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411025; continue; }
  pc = 0x411005; continue;
 }
 0x411005 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411018; continue; }
  pc = 0x411009; continue;
 }
 0x411009 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411015); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411018; continue;
 }
 0x411018 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x411023); f_00433a10(cpu);
  pc = 0x41103a; continue;
 }
 0x411025 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411031); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41103a; continue;
 }
 0x41103a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411073; continue; }
  pc = 0x41104c; continue;
 }
 0x41104c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411073; continue; }
  pc = 0x411053; continue;
 }
 0x411053 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411066; continue; }
  pc = 0x411057; continue;
 }
 0x411057 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411063); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411066; continue;
 }
 0x411066 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x411071); f_00433a10(cpu);
  pc = 0x411088; continue;
 }
 0x411073 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41107f); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x411088; continue;
 }
 0x411088 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4110cb; continue; }
  pc = 0x41109a; continue;
 }
 0x41109a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4110cb; continue; }
  pc = 0x4110a1; continue;
 }
 0x4110a1 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4110b4; continue; }
  pc = 0x4110a5; continue;
 }
 0x4110a5 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4110b1); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4110b4; continue;
 }
 0x4110b4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x4110bf); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x4110cb => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4110d7); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004110f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4110f0); }
 let mut pc: u32 = 0x4110f0;
 loop { match pc {
 0x4110f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411126; continue; }
  pc = 0x411100; continue;
 }
 0x411100 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x411126; continue; }
  pc = 0x411108; continue;
 }
 0x411108 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x41111c; continue; }
  pc = 0x41110d; continue;
 }
 0x41110d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411119); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41111c; continue;
 }
 0x41111c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411124); f_00433a10(cpu);
  pc = 0x41113c; continue;
 }
 0x411126 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411133); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41113c; continue;
 }
 0x41113c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411175; continue; }
  pc = 0x41114e; continue;
 }
 0x41114e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411175; continue; }
  pc = 0x411155; continue;
 }
 0x411155 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411168; continue; }
  pc = 0x411159; continue;
 }
 0x411159 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411165); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411168; continue;
 }
 0x411168 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x411173); f_00433a10(cpu);
  pc = 0x41118a; continue;
 }
 0x411175 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411181); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41118a; continue;
 }
 0x41118a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4111c3; continue; }
  pc = 0x41119c; continue;
 }
 0x41119c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4111c3; continue; }
  pc = 0x4111a3; continue;
 }
 0x4111a3 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4111b6; continue; }
  pc = 0x4111a7; continue;
 }
 0x4111a7 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4111b3); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4111b6; continue;
 }
 0x4111b6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x4111c1); f_00433a10(cpu);
  pc = 0x4111d8; continue;
 }
 0x4111c3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4111cf); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4111d8; continue;
 }
 0x4111d8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x41121b; continue; }
  pc = 0x4111ea; continue;
 }
 0x4111ea => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x41121b; continue; }
  pc = 0x4111f1; continue;
 }
 0x4111f1 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411204; continue; }
  pc = 0x4111f5; continue;
 }
 0x4111f5 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411201); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411204; continue;
 }
 0x411204 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x41120f); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x41121b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411227); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00411240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x411240); }
 let mut pc: u32 = 0x411240;
 loop { match pc {
 0x411240 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411276; continue; }
  pc = 0x411250; continue;
 }
 0x411250 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x411276; continue; }
  pc = 0x411258; continue;
 }
 0x411258 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x41126c; continue; }
  pc = 0x41125d; continue;
 }
 0x41125d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411269); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41126c; continue;
 }
 0x41126c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411274); f_00433a10(cpu);
  pc = 0x41128c; continue;
 }
 0x411276 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411283); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41128c; continue;
 }
 0x41128c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x48u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4112c5; continue; }
  pc = 0x41129e; continue;
 }
 0x41129e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4112c5; continue; }
  pc = 0x4112a5; continue;
 }
 0x4112a5 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4112b8; continue; }
  pc = 0x4112a9; continue;
 }
 0x4112a9 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4112b5); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4112b8; continue;
 }
 0x4112b8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x4112c3); f_00433a10(cpu);
  pc = 0x4112da; continue;
 }
 0x4112c5 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4112d1); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4112da; continue;
 }
 0x4112da => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x4cu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411313; continue; }
  pc = 0x4112ec; continue;
 }
 0x4112ec => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411313; continue; }
  pc = 0x4112f3; continue;
 }
 0x4112f3 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411306; continue; }
  pc = 0x4112f7; continue;
 }
 0x4112f7 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411303); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411306; continue;
 }
 0x411306 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x411311); f_00433a10(cpu);
  pc = 0x411328; continue;
 }
 0x411313 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41131f); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x411328; continue;
 }
 0x411328 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x50u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x41136b; continue; }
  pc = 0x41133a; continue;
 }
 0x41133a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x41136b; continue; }
  pc = 0x411341; continue;
 }
 0x411341 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411354; continue; }
  pc = 0x411345; continue;
 }
 0x411345 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411351); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411354; continue;
 }
 0x411354 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x41135f); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x54u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x41136b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411377); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x54u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00411390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x411390); }
 let mut pc: u32 = 0x411390;
 loop { match pc {
 0x411390 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4113c6; continue; }
  pc = 0x4113a0; continue;
 }
 0x4113a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x4113c6; continue; }
  pc = 0x4113a8; continue;
 }
 0x4113a8 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x4113bc; continue; }
  pc = 0x4113ad; continue;
 }
 0x4113ad => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4113b9); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4113bc; continue;
 }
 0x4113bc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4113c4); f_00433a10(cpu);
  pc = 0x4113dc; continue;
 }
 0x4113c6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4113d3); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4113dc; continue;
 }
 0x4113dc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x58u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411415; continue; }
  pc = 0x4113ee; continue;
 }
 0x4113ee => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411415; continue; }
  pc = 0x4113f5; continue;
 }
 0x4113f5 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411408; continue; }
  pc = 0x4113f9; continue;
 }
 0x4113f9 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411405); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411408; continue;
 }
 0x411408 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x411413); f_00433a10(cpu);
  pc = 0x41142a; continue;
 }
 0x411415 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411421); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41142a; continue;
 }
 0x41142a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411463; continue; }
  pc = 0x41143c; continue;
 }
 0x41143c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411463; continue; }
  pc = 0x411443; continue;
 }
 0x411443 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411456; continue; }
  pc = 0x411447; continue;
 }
 0x411447 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411453); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411456; continue;
 }
 0x411456 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x411461); f_00433a10(cpu);
  pc = 0x411478; continue;
 }
 0x411463 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41146f); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x411478; continue;
 }
 0x411478 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x60u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4114bb; continue; }
  pc = 0x41148a; continue;
 }
 0x41148a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4114bb; continue; }
  pc = 0x411491; continue;
 }
 0x411491 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4114a4; continue; }
  pc = 0x411495; continue;
 }
 0x411495 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4114a1); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4114a4; continue;
 }
 0x4114a4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x4114af); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x64u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x4114bb => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4114c7); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x64u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004114e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4114e0); }
 let mut pc: u32 = 0x4114e0;
 loop { match pc {
 0x4114e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411516; continue; }
  pc = 0x4114f0; continue;
 }
 0x4114f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x411516; continue; }
  pc = 0x4114f8; continue;
 }
 0x4114f8 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x41150c; continue; }
  pc = 0x4114fd; continue;
 }
 0x4114fd => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411509); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41150c; continue;
 }
 0x41150c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411514); f_00433a10(cpu);
  pc = 0x41152c; continue;
 }
 0x411516 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411523); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41152c; continue;
 }
 0x41152c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x78u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411565; continue; }
  pc = 0x41153e; continue;
 }
 0x41153e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411565; continue; }
  pc = 0x411545; continue;
 }
 0x411545 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411558; continue; }
  pc = 0x411549; continue;
 }
 0x411549 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411555); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411558; continue;
 }
 0x411558 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x411563); f_00433a10(cpu);
  pc = 0x41157a; continue;
 }
 0x411565 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411571); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41157a; continue;
 }
 0x41157a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x7cu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4115b3; continue; }
  pc = 0x41158c; continue;
 }
 0x41158c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4115b3; continue; }
  pc = 0x411593; continue;
 }
 0x411593 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4115a6; continue; }
  pc = 0x411597; continue;
 }
 0x411597 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4115a3); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4115a6; continue;
 }
 0x4115a6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x4115b1); f_00433a10(cpu);
  pc = 0x4115c8; continue;
 }
 0x4115b3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4115bf); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4115c8; continue;
 }
 0x4115c8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x80u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411611; continue; }
  pc = 0x4115dd; continue;
 }
 0x4115dd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411611; continue; }
  pc = 0x4115e4; continue;
 }
 0x4115e4 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4115f7; continue; }
  pc = 0x4115e8; continue;
 }
 0x4115e8 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4115f4); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4115f7; continue;
 }
 0x4115f7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x411602); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x84u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x411611 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41161d); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x84u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00411640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x411640); }
 let mut pc: u32 = 0x411640;
 loop { match pc {
 0x411640 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411676; continue; }
  pc = 0x411650; continue;
 }
 0x411650 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x411676; continue; }
  pc = 0x411658; continue;
 }
 0x411658 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x41166c; continue; }
  pc = 0x41165d; continue;
 }
 0x41165d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411669); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41166c; continue;
 }
 0x41166c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411674); f_00433a10(cpu);
  pc = 0x41168c; continue;
 }
 0x411676 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411683); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41168c; continue;
 }
 0x41168c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x88u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4116c8; continue; }
  pc = 0x4116a1; continue;
 }
 0x4116a1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4116c8; continue; }
  pc = 0x4116a8; continue;
 }
 0x4116a8 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4116bb; continue; }
  pc = 0x4116ac; continue;
 }
 0x4116ac => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4116b8); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4116bb; continue;
 }
 0x4116bb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x4116c6); f_00433a10(cpu);
  pc = 0x4116dd; continue;
 }
 0x4116c8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4116d4); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4116dd; continue;
 }
 0x4116dd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x8cu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411719; continue; }
  pc = 0x4116f2; continue;
 }
 0x4116f2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411719; continue; }
  pc = 0x4116f9; continue;
 }
 0x4116f9 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41170c; continue; }
  pc = 0x4116fd; continue;
 }
 0x4116fd => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411709); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41170c; continue;
 }
 0x41170c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x411717); f_00433a10(cpu);
  pc = 0x41172e; continue;
 }
 0x411719 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411725); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41172e; continue;
 }
 0x41172e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x90u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411777; continue; }
  pc = 0x411743; continue;
 }
 0x411743 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411777; continue; }
  pc = 0x41174a; continue;
 }
 0x41174a => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41175d; continue; }
  pc = 0x41174e; continue;
 }
 0x41174e => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x41175a); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41175d; continue;
 }
 0x41175d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x411768); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x94u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x411777 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411783); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x94u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004117a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4117a0); }
 let mut pc: u32 = 0x4117a0;
 loop { match pc {
 0x4117a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4117d6; continue; }
  pc = 0x4117b0; continue;
 }
 0x4117b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x4117d6; continue; }
  pc = 0x4117b8; continue;
 }
 0x4117b8 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x4117cc; continue; }
  pc = 0x4117bd; continue;
 }
 0x4117bd => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4117c9); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4117cc; continue;
 }
 0x4117cc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4117d4); f_00433a10(cpu);
  pc = 0x4117ec; continue;
 }
 0x4117d6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4117e3); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4117ec; continue;
 }
 0x4117ec => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x98u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411828; continue; }
  pc = 0x411801; continue;
 }
 0x411801 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411828; continue; }
  pc = 0x411808; continue;
 }
 0x411808 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41181b; continue; }
  pc = 0x41180c; continue;
 }
 0x41180c => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411818); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41181b; continue;
 }
 0x41181b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x411826); f_00433a10(cpu);
  pc = 0x41183d; continue;
 }
 0x411828 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411834); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41183d; continue;
 }
 0x41183d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x9cu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411879; continue; }
  pc = 0x411852; continue;
 }
 0x411852 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411879; continue; }
  pc = 0x411859; continue;
 }
 0x411859 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41186c; continue; }
  pc = 0x41185d; continue;
 }
 0x41185d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411869); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41186c; continue;
 }
 0x41186c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x411877); f_00433a10(cpu);
  pc = 0x41188e; continue;
 }
 0x411879 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411885); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41188e; continue;
 }
 0x41188e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xa0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4118d7; continue; }
  pc = 0x4118a3; continue;
 }
 0x4118a3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4118d7; continue; }
  pc = 0x4118aa; continue;
 }
 0x4118aa => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4118bd; continue; }
  pc = 0x4118ae; continue;
 }
 0x4118ae => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4118ba); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4118bd; continue;
 }
 0x4118bd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x4118c8); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0xa4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x4118d7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4118e3); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0xa4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00411900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x411900); }
 let mut pc: u32 = 0x411900;
 loop { match pc {
 0x411900 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411936; continue; }
  pc = 0x411910; continue;
 }
 0x411910 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x411936; continue; }
  pc = 0x411918; continue;
 }
 0x411918 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x41192c; continue; }
  pc = 0x41191d; continue;
 }
 0x41191d => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411929); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41192c; continue;
 }
 0x41192c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411934); f_00433a10(cpu);
  pc = 0x41194c; continue;
 }
 0x411936 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411943); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41194c; continue;
 }
 0x41194c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xa8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411988; continue; }
  pc = 0x411961; continue;
 }
 0x411961 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411988; continue; }
  pc = 0x411968; continue;
 }
 0x411968 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41197b; continue; }
  pc = 0x41196c; continue;
 }
 0x41196c => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411978); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x41197b; continue;
 }
 0x41197b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x411986); f_00433a10(cpu);
  pc = 0x41199d; continue;
 }
 0x411988 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411994); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x41199d; continue;
 }
 0x41199d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xacu32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4119d9; continue; }
  pc = 0x4119b2; continue;
 }
 0x4119b2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4119d9; continue; }
  pc = 0x4119b9; continue;
 }
 0x4119b9 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4119cc; continue; }
  pc = 0x4119bd; continue;
 }
 0x4119bd => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4119c9); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4119cc; continue;
 }
 0x4119cc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x4119d7); f_00433a10(cpu);
  pc = 0x4119ee; continue;
 }
 0x4119d9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4119e5); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4119ee; continue;
 }
 0x4119ee => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xb0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x411a37; continue; }
  pc = 0x411a03; continue;
 }
 0x411a03 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411a37; continue; }
  pc = 0x411a0a; continue;
 }
 0x411a0a => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411a1d; continue; }
  pc = 0x411a0e; continue;
 }
 0x411a0e => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411a1a); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411a1d; continue;
 }
 0x411a1d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x6cu32); cpu.ecx = v; }
  cpu.push(0x411a28); f_00433a10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0xb4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x411a37 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411a43); f_00436fd0(cpu);
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0xb4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00411a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x411a60); }
 let mut pc: u32 = 0x411a60;
 loop { match pc {
 0x411a60 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = 0x24u32; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x411a7b; continue;
 }
 0x411a7b => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x411a8a; continue; }
  pc = 0x411a86; continue;
 }
 0x411a86 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x411a8d; continue;
 }
 0x411a8a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x411a8d; continue;
 }
 0x411a8d => {
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x411c83; continue; }
  pc = 0x411a95; continue;
 }
 0x411a95 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x411ad0; continue; }
  pc = 0x411a99; continue;
 }
 0x411a99 => {
  { cpu.sub32(cpu.ecx, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x411ad0; continue; }
  pc = 0x411a9e; continue;
 }
 0x411a9e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x411ad0; continue; }
  pc = 0x411aa5; continue;
 }
 0x411aa5 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x411aad; continue; }
  pc = 0x411aa9; continue;
 }
 0x411aa9 => {
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x411ac0; continue; }
  pc = 0x411aad; continue;
 }
 0x411aad => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411ab9); f_0042d340(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411ac0; continue;
 }
 0x411ac0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x411acc); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x411ae4; continue;
 }
 0x411ad0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x411adc); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x411ae4; continue;
 }
 0x411ae4 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x411b3d; continue; }
  pc = 0x411aee; continue;
 }
 0x411aee => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x411b0b); f_00441d00(cpu);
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
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x411b5a; continue;
 }
 0x411b3d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x411b4a); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x411b5a; continue;
 }
 0x411b5a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x4de69cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411b6b); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x411b80; continue; }
  pc = 0x411b72; continue;
 }
 0x411b72 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x1u32; cpu.ecx = v; }
  pc = 0x411c30; continue;
 }
 0x411b80 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x4de694u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411b91); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x411ba6; continue; }
  pc = 0x411b98; continue;
 }
 0x411b98 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x2u32; cpu.ecx = v; }
  pc = 0x411c30; continue;
 }
 0x411ba6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x4e0668u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411bb7); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x411bc9; continue; }
  pc = 0x411bbe; continue;
 }
 0x411bbe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x8u32; cpu.ecx = v; }
  pc = 0x411c30; continue;
 }
 0x411bc9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x4e0660u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411bda); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x411bec; continue; }
  pc = 0x411be1; continue;
 }
 0x411be1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x10u32; cpu.ecx = v; }
  pc = 0x411c30; continue;
 }
 0x411bec => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x4e0658u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411bfd); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x411c0f; continue; }
  pc = 0x411c04; continue;
 }
 0x411c04 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x20u32; cpu.ecx = v; }
  pc = 0x411c30; continue;
 }
 0x411c0f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x4e0650u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411c20); f_004c3c10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x411c33; continue; }
  pc = 0x411c27; continue;
 }
 0x411c27 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x40u32; cpu.ecx = v; }
  pc = 0x411c30; continue;
 }
 0x411c30 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  pc = 0x411c33; continue;
 }
 0x411c33 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x411c6c; continue; }
  pc = 0x411c3b; continue;
 }
 0x411c3b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x411c68; continue; }
  pc = 0x411c4c; continue;
 }
 0x411c4c => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x411c68; continue; }
  pc = 0x411c50; continue;
 }
 0x411c50 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x411c5f; continue; }
  pc = 0x411c56; continue;
 }
 0x411c56 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411c5c); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x411c5f; continue;
 }
 0x411c5f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x411c65); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x411c68; continue;
 }
 0x411c68 => {
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x411c6c; continue;
 }
 0x411c6c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x411a7b; continue;
 }
 0x411c83 => {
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
pub fn f_00411c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x411c90); }
 let mut pc: u32 = 0x411c90;
 loop { match pc {
 0x411c90 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d12fbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x411dc1; continue; }
  pc = 0x411cc3; continue;
 }
 0x411cc3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x411dc1; continue; }
  pc = 0x411ccf; continue;
 }
 0x411ccf => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x411cf7; continue; }
  pc = 0x411cd4; continue;
 }
 0x411cd4 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x411ce8; continue; }
  pc = 0x411cd9; continue;
 }
 0x411cd9 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411ce5); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411ce8; continue;
 }
 0x411ce8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x411cf3); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x411d0c; continue;
 }
 0x411cf7 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x411d04); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x411d0c; continue;
 }
 0x411d0c => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x411d5f; continue; }
  pc = 0x411d14; continue;
 }
 0x411d14 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411d31); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x411d7c; continue;
 }
 0x411d5f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x411d6c); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x411d7c; continue;
 }
 0x411d7c => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x411d8f); f_00499090(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x411dc1; continue; }
  pc = 0x411da1; continue;
 }
 0x411da1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebp); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x411dbd; continue; }
  pc = 0x411db2; continue;
 }
 0x411db2 => {
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x411dbd; continue; }
  pc = 0x411db6; continue;
 }
 0x411db6 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x411dbd); f_00405520(cpu);
  pc = 0x411dbd; continue;
 }
 0x411dbd => {
  { let v: u32 = cpu.ebp; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  pc = 0x411dc1; continue;
 }
 0x411dc1 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x411dc8); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = 0x1u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x411e1f; continue; }
  pc = 0x411ddd; continue;
 }
 0x411ddd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x411de7); f_00412750(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411df4); f_00405840(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x411e02); f_00412750(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411e0f); f_00405840(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x411e1b); f_004127c0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x411e21; continue;
 }
 0x411e1f => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x411e21; continue;
 }
 0x411e21 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x100u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x100u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x411e53; continue; }
  pc = 0x411e40; continue;
 }
 0x411e40 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x411e4e); f_004c2090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x411e53; continue;
 }
 0x411e53 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x411e68; continue; }
  pc = 0x411e5d; continue;
 }
 0x411e5d => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x411e68); f_004bee60(cpu);
  pc = 0x411e68; continue;
 }
 0x411e68 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00411e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x411e90); }
 let mut pc: u32 = 0x411e90;
 loop { match pc {
 0x411e90 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x411ed1; continue; }
  pc = 0x411ea5; continue;
 }
 0x411ea5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411ed1; continue; }
  pc = 0x411eac; continue;
 }
 0x411eac => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411ebe; continue; }
  pc = 0x411eb0; continue;
 }
 0x411eb0 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411ebb); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x411ebe; continue;
 }
 0x411ebe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x411ec6); f_004339b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x411ed1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x411edd); f_00436fd0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00411ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x411ef0); }
 let mut pc: u32 = 0x411ef0;
 loop { match pc {
 0x411ef0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x411f32; continue; }
  pc = 0x411f05; continue;
 }
 0x411f05 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x411f32; continue; }
  pc = 0x411f0c; continue;
 }
 0x411f0c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x411f1e; continue; }
  pc = 0x411f10; continue;
 }
 0x411f10 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x411f1b); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x411f1e; continue;
 }
 0x411f1e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x411f26); f_004339b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x411f32 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x411f3e); f_00436fd0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00411f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x411f50); }
 let mut pc: u32 = 0x411f50;
 loop { match pc {
 0x411f50 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1318u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x411f9e; continue; }
  pc = 0x411f7b; continue;
 }
 0x411f7b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x411f9e; continue; }
  pc = 0x411f82; continue;
 }
 0x411f82 => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x411f94; continue; }
  pc = 0x411f86; continue;
 }
 0x411f86 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x411f91); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411f94; continue;
 }
 0x411f94 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x411f9c); f_004339b0(cpu);
  pc = 0x411faf; continue;
 }
 0x411f9e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x411faa); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x411faf; continue;
 }
 0x411faf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4120d0; continue; }
  pc = 0x411fc0; continue;
 }
 0x411fc0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4120d0; continue; }
  pc = 0x411fcb; continue;
 }
 0x411fcb => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x411ff2; continue; }
  pc = 0x411fd0; continue;
 }
 0x411fd0 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x411fe3; continue; }
  pc = 0x411fd5; continue;
 }
 0x411fd5 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x411fe0); f_0042d340(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x411fe3; continue;
 }
 0x411fe3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x411fee); f_00433730(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x412007; continue;
 }
 0x411ff2 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x411fff); f_00436fd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.esi = v; }
  pc = 0x412007; continue;
 }
 0x412007 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41205c; continue; }
  pc = 0x412011; continue;
 }
 0x412011 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41202e); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x412077; continue;
 }
 0x41205c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x412067); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x412077; continue;
 }
 0x412077 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x41208a); f_00499090(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x4120d0; continue; }
  pc = 0x4120a3; continue;
 }
 0x4120a3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4120d0; continue; }
  pc = 0x4120b4; continue;
 }
 0x4120b4 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x4120d0; continue; }
  pc = 0x4120b8; continue;
 }
 0x4120b8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x4120c7; continue; }
  pc = 0x4120be; continue;
 }
 0x4120be => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4120c4); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4120c7; continue;
 }
 0x4120c7 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4120cd); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4120d0; continue;
 }
 0x4120d0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004120f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4120f0); }
 let mut pc: u32 = 0x4120f0;
 loop { match pc {
 0x4120f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x412132; continue; }
  pc = 0x412105; continue;
 }
 0x412105 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x412132; continue; }
  pc = 0x41210c; continue;
 }
 0x41210c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41211e; continue; }
  pc = 0x412110; continue;
 }
 0x412110 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41211b); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x41211e; continue;
 }
 0x41211e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x412126); f_004339b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x412132 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41213e); f_00436fd0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412150); }
 let mut pc: u32 = 0x412150;
 loop { match pc {
 0x412150 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x412192; continue; }
  pc = 0x412165; continue;
 }
 0x412165 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x412192; continue; }
  pc = 0x41216c; continue;
 }
 0x41216c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41217e; continue; }
  pc = 0x412170; continue;
 }
 0x412170 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41217b); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x41217e; continue;
 }
 0x41217e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x412186); f_004339b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x412192 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41219e); f_00436fd0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004121b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4121b0); }
 let mut pc: u32 = 0x4121b0;
 loop { match pc {
 0x4121b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x4121f2; continue; }
  pc = 0x4121c5; continue;
 }
 0x4121c5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4121f2; continue; }
  pc = 0x4121cc; continue;
 }
 0x4121cc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4121de; continue; }
  pc = 0x4121d0; continue;
 }
 0x4121d0 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4121db); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x4121de; continue;
 }
 0x4121de => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4121e6); f_004339b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x4121f2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4121fe); f_00436fd0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412210); }
 let mut pc: u32 = 0x412210;
 loop { match pc {
 0x412210 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x412252; continue; }
  pc = 0x412225; continue;
 }
 0x412225 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x412252; continue; }
  pc = 0x41222c; continue;
 }
 0x41222c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41223e; continue; }
  pc = 0x412230; continue;
 }
 0x412230 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41223b); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x41223e; continue;
 }
 0x41223e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x412246); f_004339b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x412252 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41225e); f_00436fd0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412270); }
 let mut pc: u32 = 0x412270;
 loop { match pc {
 0x412270 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x4122b2; continue; }
  pc = 0x412285; continue;
 }
 0x412285 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4122b2; continue; }
  pc = 0x41228c; continue;
 }
 0x41228c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x41229e; continue; }
  pc = 0x412290; continue;
 }
 0x412290 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41229b); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x41229e; continue;
 }
 0x41229e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4122a6); f_004339b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x4122b2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4122be); f_00436fd0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004122d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4122d0); }
 let mut pc: u32 = 0x4122d0;
 loop { match pc {
 0x4122d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x412312; continue; }
  pc = 0x4122e5; continue;
 }
 0x4122e5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x412312; continue; }
  pc = 0x4122ec; continue;
 }
 0x4122ec => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4122fe; continue; }
  pc = 0x4122f0; continue;
 }
 0x4122f0 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4122fb); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x4122fe; continue;
 }
 0x4122fe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x412306); f_004339b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x412312 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x41231e); f_00436fd0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412330); }
 let mut pc: u32 = 0x412330;
 loop { match pc {
 0x412330 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1366u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x40u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x412365); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x41237f); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0x2u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x41238b; continue;
 }
 0x41238b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x412397); f_00419fd0(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4125b2; continue; }
  pc = 0x41239f; continue;
 }
 0x41239f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x4123a8); f_0041a030(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4123cc; continue; }
  pc = 0x4123ae; continue;
 }
 0x4123ae => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4123b9); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x4124a8; continue;
 }
 0x4123cc => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x412419; continue; }
  pc = 0x4123d3; continue;
 }
 0x4123d3 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4123ec); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4124a5; continue;
 }
 0x412419 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x4124a8; continue; }
  pc = 0x412421; continue;
 }
 0x412421 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x412429); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x412462; continue; }
  pc = 0x412432; continue;
 }
 0x412432 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x412462; continue; }
  pc = 0x41243b; continue;
 }
 0x41243b => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x412441; continue;
 }
 0x412441 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x412454; continue; }
  pc = 0x412448; continue;
 }
 0x412448 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x412441; continue;
 }
 0x412454 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x4124a8; continue;
 }
 0x412462 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41247d); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x4124a5; continue;
 }
 0x4124a5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x4124a8; continue;
 }
 0x4124a8 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41259d; continue; }
  pc = 0x4124b3; continue;
 }
 0x4124b3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41259d; continue; }
  pc = 0x4124be; continue;
 }
 0x4124be => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4124c9); f_004371d0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41259d; continue; }
  pc = 0x4124d1; continue;
 }
 0x4124d1 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x4124d8); f_004341e0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u8 = 0x3u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4124f5; continue; }
  pc = 0x4124e8; continue;
 }
 0x4124e8 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4124f1); f_00436700(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x4124f7; continue;
 }
 0x4124f5 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x4124f7; continue;
 }
 0x4124f7 => {
  { let v: u8 = 0x2u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4124fb; continue;
 }
 0x4124fb => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x412504); f_00419fd0(cpu);
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x41258f; continue; }
  pc = 0x41250c; continue;
 }
 0x41250c => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x412515); f_0041a030(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x412556; continue; }
  pc = 0x41251e; continue;
 }
 0x41251e => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x412525); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u8 = 0x4u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x412546; continue; }
  pc = 0x412535; continue;
 }
 0x412535 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x412542); f_00407a80(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x412548; continue;
 }
 0x412546 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x412548; continue;
 }
 0x412548 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = 0x2u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x412556); f_00407450(cpu);
  pc = 0x412556; continue;
 }
 0x412556 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x41255f); f_004332a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x5u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x41256f); f_004077c0(cpu);
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x41257b); f_0049a0c0(cpu);
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x412587); f_00424820(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x4124fb; continue;
 }
 0x41258f => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x412598); f_00437460(cpu);
  pc = 0x41238b; continue;
 }
 0x41259d => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x4d74b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4df360u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4125b2); f_004c204b(cpu);
  pc = 0x4125b2; continue;
 }
 0x4125b2 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x4125dd; continue; }
  pc = 0x4125be; continue;
 }
 0x4125be => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4125da; continue; }
  pc = 0x4125cf; continue;
 }
 0x4125cf => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4125da; continue; }
  pc = 0x4125d3; continue;
 }
 0x4125d3 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4125da); f_00405520(cpu);
  pc = 0x4125da; continue;
 }
 0x4125da => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4125dd; continue;
 }
 0x4125dd => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x4125f0; continue; }
  pc = 0x4125eb; continue;
 }
 0x4125eb => {
  cpu.push(0x4125f0); f_004053c0(cpu);
  pc = 0x4125f0; continue;
 }
 0x4125f0 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_00412605(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412605); }
 let mut pc: u32 = 0x412605;
 loop { match pc {
 0x412605 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x412611); f_00419e90(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e066cu32; cpu.push(v); }
  cpu.push(0x41261c); f_0042d110(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  cpu.push(0x41262a); f_0040f980(cpu);
  { let v: u32 = 0x412630u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412630); }
 let mut pc: u32 = 0x412630;
 loop { match pc {
 0x412630 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41265e; continue; }
  pc = 0x41263b; continue;
 }
 0x41263b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x412657; continue; }
  pc = 0x41264c; continue;
 }
 0x41264c => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x412657; continue; }
  pc = 0x412650; continue;
 }
 0x412650 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x412657); f_00405520(cpu);
  pc = 0x412657; continue;
 }
 0x412657 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x41265e; continue;
 }
 0x41265e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x412671; continue; }
  pc = 0x41266c; continue;
 }
 0x41266c => {
  cpu.push(0x412671); f_004053c0(cpu);
  pc = 0x412671; continue;
 }
 0x412671 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412690); }
 let mut pc: u32 = 0x412690;
 loop { match pc {
 0x412690 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1386u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x134u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4126b6); f_00419db0(cpu);
  { let v: u32 = cpu.r32(0x150u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x144u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4126cf); f_0040f980(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4126d8); f_004247f0(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d54bcu32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x148u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4126fd); f_0041a440(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x41270b); f_00412330(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x0u8; cpu.w8(0x144u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41271e); f_00437a70(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x144u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x412732); f_00419d00(cpu);
  { let v: u32 = cpu.r32(0x13cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x140u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412750); }
 let mut pc: u32 = 0x412750;
 loop { match pc {
 0x412750 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x412798; continue; }
  pc = 0x412760; continue;
 }
 0x412760 => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x412798; continue; }
  pc = 0x412765; continue;
 }
 0x412765 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x412798; continue; }
  pc = 0x41276c; continue;
 }
 0x41276c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x412774; continue; }
  pc = 0x412770; continue;
 }
 0x412770 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x412783; continue; }
  pc = 0x412774; continue;
 }
 0x412774 => {
  { let v = 0x4df314u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x412780); f_0042d340(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x412783; continue;
 }
 0x412783 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x412792); f_00433730(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x412798 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4df410u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4127a4); f_00436fd0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x500a98u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004127c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4127c0); }
 let mut pc: u32 = 0x4127c0;
 loop { match pc {
 0x4127c0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1398u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x412829; continue; }
  pc = 0x412808; continue;
 }
 0x412808 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x412829; continue; }
  pc = 0x412811; continue;
 }
 0x412811 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x412820; continue; }
  pc = 0x412817; continue;
 }
 0x412817 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41281d); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x412820; continue;
 }
 0x412820 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x412826); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x412829; continue;
 }
 0x412829 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x412856; continue; }
  pc = 0x412835; continue;
 }
 0x412835 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x412856; continue; }
  pc = 0x41283e; continue;
 }
 0x41283e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x41284d; continue; }
  pc = 0x412844; continue;
 }
 0x412844 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41284a); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41284d; continue;
 }
 0x41284d => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x412853); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x412856; continue;
 }
 0x412856 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412870); }
 let mut pc: u32 = 0x412870;
 loop { match pc {
 0x412870 => {
  cpu.push(0x412875); f_00412880(cpu);
  pc = 0x4128b0; continue;
 }
 0x4128b0 => {
  { let v = 0x4128c0u32; cpu.push(v); }
  cpu.push(0x4128ba); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412880); }
 let mut pc: u32 = 0x412880;
 loop { match pc {
 0x412880 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v = 0x4128e0u32; cpu.push(v); }
  { let v = 0x4e0688u32; cpu.push(v); }
  { let v = 0x4e06b0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e06a0u32; cpu.push(v); }
  { let v: u32 = 0x501a00u32; cpu.ecx = v; }
  cpu.push(0x4128a2); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004128c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4128c0); }
 let mut pc: u32 = 0x4128c0;
 loop { match pc {
 0x4128c0 => {
  { let v: u8 = cpu.r8(0x5019f8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x4128de; continue; }
  pc = 0x4128cc; continue;
 }
 0x4128cc => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x5019f8u32, v); }
  { let v: u32 = 0x501a00u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x4128de => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4243d0 => {
  { let v: u32 = cpu.r32(0x504248u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x4243dc; continue;
 }
 0x4243dc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x424401; continue;
 }
 0x424401 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x424413; continue; }
  pc = 0x424406; continue;
 }
 0x424406 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  pc = 0x424413; continue;
 }
 0x424413 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x424401; continue; }
  pc = 0x42441a; continue;
 }
 0x42441a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x424431; continue; }
  pc = 0x424421; continue;
 }
 0x424421 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x424427); f_004c2085(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x424431; continue;
 }
 0x424431 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004128e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4128e0); }
 let mut pc: u32 = 0x4128e0;
 loop { match pc {
 0x4128e0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d13bbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x4128fd); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x412926; continue; }
  pc = 0x412910; continue;
 }
 0x412910 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x412917); f_00412990(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x412926 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412940); }
 let mut pc: u32 = 0x412940;
 loop { match pc {
 0x412940 => {
  { let v: u32 = 0x501a00u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412950); }
 let mut pc: u32 = 0x412950;
 loop { match pc {
 0x412950 => {
  pc = 0x412960; continue;
 }
 0x412960 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x413db0u32; cpu.w32(0x4e068cu32, v); }
  { let v: u32 = 0x9b2d10u32; cpu.w32(0x4e0690u32, v); }
  { let v: u32 = 0x413fa0u32; cpu.w32(0x4e0694u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4e0698u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4e069cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412990); }
 let mut pc: u32 = 0x412990;
 loop { match pc {
 0x412990 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1440u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x34u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4129b7); f_004247f0(cpu);
  { let v: u32 = 0x4d54dcu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x4129cd); f_0049a160(cpu);
  { let v: u32 = 0x4d54d4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x4129eb); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x412a06); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x412a21); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = 0x1acu32; cpu.push(v); }
  { let v: u8 = 0x4u8; cpu.w8(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d54c4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x412a3c); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u8 = 0x5u8; cpu.w8(0x4cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x412b64; continue; }
  pc = 0x412a52; continue;
 }
 0x412a52 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x412a59); f_0049d320(cpu);
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x160u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x164u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x168u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x17cu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x16cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x170u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x174u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x178u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x412a9f); f_0049f640(cpu);
  { let v: u32 = 0xc1a00000u32; cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x190u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x198u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x19cu32.wrapping_add(cpu.edi), v); }
  { let v = 0x168u32; cpu.push(v); }
  { let v: u32 = 0xffffb1e0u32; cpu.w32(0x1a0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x4d541cu32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = 0x1u8; cpu.w8(0xe4u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x412ad7); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x7u8; cpu.w8(0x4cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x412af0; continue; }
  pc = 0x412ae7; continue;
 }
 0x412ae7 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x412aee); f_004ae850(cpu);
  pc = 0x412af2; continue;
 }
 0x412af0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x412af2; continue;
 }
 0x412af2 => {
  { let v = 0x168u32; cpu.push(v); }
  { let v: u8 = 0x6u8; cpu.w8(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1a4u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x412b07); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x8u8; cpu.w8(0x4cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x412b20; continue; }
  pc = 0x412b17; continue;
 }
 0x412b17 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x412b1e); f_004ae850(cpu);
  pc = 0x412b22; continue;
 }
 0x412b20 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x412b22; continue;
 }
 0x412b22 => {
  { let v = 0x160u32; cpu.push(v); }
  { let v: u8 = 0x6u8; cpu.w8(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1a8u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x412b37); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x9u8; cpu.w8(0x4cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x412b58; continue; }
  pc = 0x412b47; continue;
 }
 0x412b47 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x412b4e); f_0040f640(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x18cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x412b66; continue;
 }
 0x412b58 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18cu32.wrapping_add(cpu.edi), v); }
  pc = 0x412b66; continue;
 }
 0x412b64 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x412b66; continue;
 }
 0x412b66 => {
  { let v: u32 = 0x42c80000u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x42480000u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x43c80000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x43960000u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = 0x9b2ad8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x4e06d4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x4u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3dcccccdu32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x412be8); f_004a1600(cpu);
  { let v = 0x19cu32; cpu.push(v); }
  cpu.push(0x412bf2); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0xau8; cpu.w8(0x4cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x412c0b; continue; }
  pc = 0x412c02; continue;
 }
 0x412c02 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x412c09); f_004ac830(cpu);
  pc = 0x412c0d; continue;
 }
 0x412c0b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x412c0d; continue;
 }
 0x412c0d => {
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18cu32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x412c2a); f_004a01a0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x4df6b0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.push(0x412c48); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x9b2ad8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x412c57); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x9b2a98u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x412c64); cpu.call(t);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xafu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4e06c8u32; cpu.push(v); }
  cpu.push(0x412c7d); f_00405840(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x412c85); f_004ad010(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x7du32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4e06c0u32; cpu.push(v); }
  cpu.push(0x412c9c); f_00405840(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x412ca4); f_004ad010(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x64u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4e06b8u32; cpu.push(v); }
  cpu.push(0x412cbc); f_00405840(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x412cc4); f_004ad010(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x9b2d10u32; cpu.push(v); }
  { let v = 0x9b2d10u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x412cd7); f_0041af60(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x9b2cc0u32; cpu.push(v); }
  { let v = 0x9b2cc0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x412cea); f_0041af60(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x412cf4); f_0049f360(cpu);
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x40u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412d10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412d10); }
 let mut pc: u32 = 0x412d10;
 loop { match pc {
 0x412d10 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x412d18); f_00412d50(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x412d28; continue; }
  pc = 0x412d1f; continue;
 }
 0x412d1f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x412d25); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x412d28; continue;
 }
 0x412d28 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412d30); }
 let mut pc: u32 = 0x412d30;
 loop { match pc {
 0x412d30 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x412d38); f_0041add0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x412d48; continue; }
  pc = 0x412d3f; continue;
 }
 0x412d3f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x412d45); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x412d48; continue;
 }
 0x412d48 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412d50); }
 let mut pc: u32 = 0x412d50;
 loop { match pc {
 0x412d50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1479u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d54c4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = 0x3u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x412d90; continue; }
  pc = 0x412d86; continue;
 }
 0x412d86 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x412d8d); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x412d90; continue;
 }
 0x412d90 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x412da1; continue; }
  pc = 0x412d97; continue;
 }
 0x412d97 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x412d9e); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x412da1; continue;
 }
 0x412da1 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x412dd5; continue; }
  pc = 0x412dad; continue;
 }
 0x412dad => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x412dd2; continue; }
  pc = 0x412db6; continue;
 }
 0x412db6 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x412dd2; continue; }
  pc = 0x412dba; continue;
 }
 0x412dba => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x412dc9; continue; }
  pc = 0x412dc0; continue;
 }
 0x412dc0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x412dc6); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x412dc9; continue;
 }
 0x412dc9 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x412dcf); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x412dd2; continue;
 }
 0x412dd2 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  pc = 0x412dd5; continue;
 }
 0x412dd5 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x412e09; continue; }
  pc = 0x412de1; continue;
 }
 0x412de1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x412e06; continue; }
  pc = 0x412dea; continue;
 }
 0x412dea => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x412e06; continue; }
  pc = 0x412dee; continue;
 }
 0x412dee => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x412dfd; continue; }
  pc = 0x412df4; continue;
 }
 0x412df4 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x412dfa); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x412dfd; continue;
 }
 0x412dfd => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x412e03); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x412e06; continue;
 }
 0x412e06 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  pc = 0x412e09; continue;
 }
 0x412e09 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x412e3c; continue; }
  pc = 0x412e14; continue;
 }
 0x412e14 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x412e39; continue; }
  pc = 0x412e1d; continue;
 }
 0x412e1d => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x412e39; continue; }
  pc = 0x412e21; continue;
 }
 0x412e21 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x412e30; continue; }
  pc = 0x412e27; continue;
 }
 0x412e27 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x412e2d); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x412e30; continue;
 }
 0x412e30 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x412e36); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x412e39; continue;
 }
 0x412e39 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x412e3c; continue;
 }
 0x412e3c => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x412e4b); f_0041add0(cpu);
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
pub fn f_00412e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412e60); }
 let mut pc: u32 = 0x412e60;
 loop { match pc {
 0x412e60 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x412e74); f_00412e80(cpu);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00412e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x412e80); }
 let mut pc: u32 = 0x412e80;
 loop { match pc {
 0x412e80 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.ecx); cpu.ebp = v; }
  if !cpu.zf { pc = 0x412eb1; continue; }
  pc = 0x412e94; continue;
 }
 0x412e94 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x412e9e); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x412f5c; continue;
 }
 0x412eb1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x412ecb; continue; }
  pc = 0x412eb8; continue;
 }
 0x412eb8 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x412f2d; continue;
 }
 0x412ecb => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x412f5c; continue; }
  pc = 0x412ed3; continue;
 }
 0x412ed3 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x412eda); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x412f1a; continue; }
  pc = 0x412ee3; continue;
 }
 0x412ee3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x412f1a; continue; }
  pc = 0x412eec; continue;
 }
 0x412eec => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x412f09; continue; }
  pc = 0x412ef8; continue;
 }
 0x412ef8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x412ef8; continue; }
  pc = 0x412f09; continue;
 }
 0x412f09 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x412f5c; continue;
 }
 0x412f1a => {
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
  pc = 0x412f2d; continue;
 }
 0x412f2d => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x412f34); f_00441d00(cpu);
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
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x412f5c; continue;
 }
 0x412f5c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x412faa; continue; }
  pc = 0x412f63; continue;
 }
 0x412f63 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x412faa; continue; }
  pc = 0x412f69; continue;
 }
 0x412f69 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x412f72; continue; }
  pc = 0x412f6d; continue;
 }
 0x412f6d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x412f74; continue;
 }
 0x412f72 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x412f74; continue;
 }
 0x412f74 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.esi = v; }
  cpu.push(0x412f7e); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x412f94; continue; }
  pc = 0x412f85; continue;
 }
 0x412f85 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x412f94; continue; }
  pc = 0x412f89; continue;
 }
 0x412f89 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x412f94; continue; }
  pc = 0x412f8e; continue;
 }
 0x412f8e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x412f99; continue;
 }
 0x412f94 => {
  { let v: u32 = 0x500a9cu32; cpu.eax = v; }
  pc = 0x412f99; continue;
 }
 0x412f99 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2fu8); }
  if cpu.zf { pc = 0x412faa; continue; }
  pc = 0x412f9e; continue;
 }
 0x412f9e => {
  { let v = 0x4df964u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x412faa); f_00406790(cpu);
  pc = 0x412faa; continue;
 }
 0x412faa => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.edx); cpu.ebp = v; }
  if !cpu.zf { pc = 0x412fd6; continue; }
  pc = 0x412fb9; continue;
 }
 0x412fb9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x412fc3); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x413081; continue;
 }
 0x412fd6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x412ff0; continue; }
  pc = 0x412fdd; continue;
 }
 0x412fdd => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x413052; continue;
 }
 0x412ff0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x413081; continue; }
  pc = 0x412ff8; continue;
 }
 0x412ff8 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x412fff); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x41303f; continue; }
  pc = 0x413008; continue;
 }
 0x413008 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x41303f; continue; }
  pc = 0x413011; continue;
 }
 0x413011 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41302e; continue; }
  pc = 0x41301d; continue;
 }
 0x41301d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41301d; continue; }
  pc = 0x41302e; continue;
 }
 0x41302e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x413081; continue;
 }
 0x41303f => {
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
  pc = 0x413052; continue;
 }
 0x413052 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x413059); f_00441d00(cpu);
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
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x413081; continue;
 }
 0x413081 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4130cf; continue; }
  pc = 0x413088; continue;
 }
 0x413088 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4130cf; continue; }
  pc = 0x41308e; continue;
 }
 0x41308e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x413097; continue; }
  pc = 0x413092; continue;
 }
 0x413092 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x413099; continue;
 }
 0x413097 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x413099; continue;
 }
 0x413099 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.esi = v; }
  cpu.push(0x4130a3); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4130b9; continue; }
  pc = 0x4130aa; continue;
 }
 0x4130aa => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x4130b9; continue; }
  pc = 0x4130ae; continue;
 }
 0x4130ae => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x4130b9; continue; }
  pc = 0x4130b3; continue;
 }
 0x4130b3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x4130be; continue;
 }
 0x4130b9 => {
  { let v: u32 = 0x500a9cu32; cpu.eax = v; }
  pc = 0x4130be; continue;
 }
 0x4130be => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2fu8); }
  if cpu.zf { pc = 0x4130cf; continue; }
  pc = 0x4130c3; continue;
 }
 0x4130c3 => {
  { let v = 0x4df964u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x4130cf); f_00406790(cpu);
  pc = 0x4130cf; continue;
 }
 0x4130cf => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  cpu.push(0x4130e0); f_00406d20(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4130e7); f_004133c0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004130f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4130f0); }
 let mut pc: u32 = 0x4130f0;
 loop { match pc {
 0x4130f0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1498u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x41311c; continue;
 }
 0x41311c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x413140; continue; }
  pc = 0x413124; continue;
 }
 0x413124 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x41313c; continue; }
  pc = 0x413128; continue;
 }
 0x413128 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x413140; continue; }
  pc = 0x413132; continue;
 }
 0x413132 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41311c; continue; }
  pc = 0x41313c; continue;
 }
 0x41313c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x413145; continue;
 }
 0x413140 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x413145; continue;
 }
 0x413145 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x413261; continue; }
  pc = 0x41314d; continue;
 }
 0x41314d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x413159; continue; }
  pc = 0x413154; continue;
 }
 0x413154 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x41315b; continue;
 }
 0x413159 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41315b; continue;
 }
 0x41315b => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.eax); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x413190; continue; }
  pc = 0x413162; continue;
 }
 0x413162 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x413169); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x413181; continue; }
  pc = 0x413170; continue;
 }
 0x413170 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x413181; continue; }
  pc = 0x413174; continue;
 }
 0x413174 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.ecx))); }
  if (cpu.sf == cpu.of) { pc = 0x413181; continue; }
  pc = 0x413179; continue;
 }
 0x413179 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x413186; continue;
 }
 0x413181 => {
  { let v: u32 = 0x500a9cu32; cpu.eax = v; }
  pc = 0x413186; continue;
 }
 0x413186 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2fu8); }
  if cpu.zf { pc = 0x413190; continue; }
  pc = 0x41318b; continue;
 }
 0x41318b => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x413162; continue; }
  pc = 0x413190; continue;
 }
 0x413190 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x413197); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4131af; continue; }
  pc = 0x41319e; continue;
 }
 0x41319e => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x4131af; continue; }
  pc = 0x4131a2; continue;
 }
 0x4131a2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.ecx))); }
  if (cpu.sf == cpu.of) { pc = 0x4131af; continue; }
  pc = 0x4131a7; continue;
 }
 0x4131a7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x4131b4; continue;
 }
 0x4131af => {
  { let v: u32 = 0x500a9cu32; cpu.eax = v; }
  pc = 0x4131b4; continue;
 }
 0x4131b4 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2fu8); }
  if !cpu.zf { pc = 0x4131ba; continue; }
  pc = 0x4131b9; continue;
 }
 0x4131b9 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x4131ba; continue;
 }
 0x4131ba => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x4131ca); f_00405cc0(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4131d3); f_00405ce0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x41320e; continue; }
  pc = 0x4131f2; continue;
 }
 0x4131f2 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x41320e; continue; }
  pc = 0x4131f6; continue;
 }
 0x4131f6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x413205; continue; }
  pc = 0x4131fc; continue;
 }
 0x4131fc => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x413202); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413205; continue;
 }
 0x413205 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41320b); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41320e; continue;
 }
 0x41320e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x413258; continue; }
  pc = 0x413223; continue;
 }
 0x413223 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x413250; continue; }
  pc = 0x413234; continue;
 }
 0x413234 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x413250; continue; }
  pc = 0x413238; continue;
 }
 0x413238 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x413247; continue; }
  pc = 0x41323e; continue;
 }
 0x41323e => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x413244); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413247; continue;
 }
 0x413247 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41324d); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413250; continue;
 }
 0x413250 => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x413258; continue;
 }
 0x413258 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x413261); f_004133c0(cpu);
  pc = 0x413261; continue;
 }
 0x413261 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00413280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x413280); }
 let mut pc: u32 = 0x413280;
 loop { match pc {
 0x413280 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d14b8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4132b5; continue; }
  pc = 0x4132b0; continue;
 }
 0x4132b0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x4132b7; continue;
 }
 0x4132b5 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x4132b7; continue;
 }
 0x4132b7 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4132c4; continue; }
  pc = 0x4132bf; continue;
 }
 0x4132bf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x4132c6; continue;
 }
 0x4132c4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4132c6; continue;
 }
 0x4132c6 => {
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4132d5); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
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
  { let v: u32 = 0x4df964u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x413368; continue; }
  pc = 0x41330c; continue;
 }
 0x41330c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x413317; continue; }
  pc = 0x413312; continue;
 }
 0x413312 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x413319; continue;
 }
 0x413317 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x413319; continue;
 }
 0x413319 => {
  { let v: u32 = 0x4df964u32; cpu.edi = v; }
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
  cpu.push(0x413337); f_00441d00(cpu);
  { let v: u32 = 0x4df964u32; cpu.edi = v; }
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x413368; continue;
 }
 0x413368 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x413371); f_004133c0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4133a2; continue; }
  pc = 0x413381; continue;
 }
 0x413381 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x4133a2; continue; }
  pc = 0x41338a; continue;
 }
 0x41338a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x413399; continue; }
  pc = 0x413390; continue;
 }
 0x413390 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x413396); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413399; continue;
 }
 0x413399 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41339f); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4133a2; continue;
 }
 0x4133a2 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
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
pub fn f_004133c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4133c0); }
 let mut pc: u32 = 0x4133c0;
 loop { match pc {
 0x4133c0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1594u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x134u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4133f8); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x154u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x413418); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.push(0x413430); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x413443); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x413453; continue;
 }
 0x413453 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x413477; continue; }
  pc = 0x41345b; continue;
 }
 0x41345b => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x413473; continue; }
  pc = 0x41345f; continue;
 }
 0x41345f => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x413477; continue; }
  pc = 0x413469; continue;
 }
 0x413469 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x413453; continue; }
  pc = 0x413473; continue;
 }
 0x413473 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x41347c; continue;
 }
 0x413477 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x41347c; continue;
 }
 0x41347c => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x413578; continue; }
  pc = 0x413484; continue;
 }
 0x413484 => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x41348b); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u8 = 0x2u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x413561; continue; }
  pc = 0x4134a4; continue;
 }
 0x4134a4 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x500a98u32; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x413505; continue; }
  pc = 0x4134b7; continue;
 }
 0x4134b7 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x4134d2); f_00441d00(cpu);
  { let v: u32 = 0x500a98u32; cpu.edi = v; }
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
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x41351e; continue;
 }
 0x413505 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x413510); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x41351e; continue;
 }
 0x41351e => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x3u8; cpu.w8(0x154u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v = 0x500a98u32; cpu.push(v); }
  cpu.push(0x413537); f_00405840(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x4u8; cpu.w8(0x158u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x4e06e8u32; cpu.push(v); }
  cpu.push(0x413550); f_00405840(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x158u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41355f); f_00413c20(cpu);
  pc = 0x413563; continue;
 }
 0x413561 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x413563; continue;
 }
 0x413563 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x150u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  cpu.push(0x413578); f_004ace60(cpu);
  pc = 0x413578; continue;
 }
 0x413578 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4df964u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41358e); f_00431210(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x413909; continue; }
  pc = 0x4135a5; continue;
 }
 0x4135a5 => {
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x4135a9; continue;
 }
 0x4135a9 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2eu8); }
  if cpu.zf { pc = 0x4138e5; continue; }
  pc = 0x4135b8; continue;
 }
 0x4135b8 => {
  { let v: u32 = 0x4e06e4u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4135e2; continue; }
  pc = 0x4135c1; continue;
 }
 0x4135c1 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4135cd); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x41369c; continue;
 }
 0x4135e2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x413650; continue; }
  pc = 0x4135ea; continue;
 }
 0x4135ea => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4e06e4u32); }
  if cpu.zf { pc = 0x41369c; continue; }
  pc = 0x4135f6; continue;
 }
 0x4135f6 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4135ff); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4e06e4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x413650; continue; }
  pc = 0x41360c; continue;
 }
 0x41360c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x4e06e4u32); }
  if cpu.cf { pc = 0x413650; continue; }
  pc = 0x413619; continue;
 }
 0x413619 => {
  { let v: u8 = cpu.r8(0x4e06e4u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x4e06e4u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x413641; continue; }
  pc = 0x41362c; continue;
 }
 0x41362c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x4e06e4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41362c; continue; }
  pc = 0x413641; continue;
 }
 0x413641 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x41369c; continue;
 }
 0x413650 => {
  { let v: u32 = 0x4e06e4u32; cpu.edi = v; }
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
  cpu.push(0x41366f); f_00441d00(cpu);
  { let v: u32 = 0x4e06e4u32; cpu.edi = v; }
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
  pc = 0x41369c; continue;
 }
 0x41369c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4136f3; continue; }
  pc = 0x4136aa; continue;
 }
 0x4136aa => {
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
  cpu.push(0x4136c7); f_00441d00(cpu);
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x413710; continue;
 }
 0x4136f3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x413700); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x413710; continue;
 }
 0x413710 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x413726); f_004068b0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x41373b; continue; }
  pc = 0x413736; continue;
 }
 0x413736 => {
  cpu.push(0x41373b); f_004053c0(cpu);
  pc = 0x41373b; continue;
 }
 0x41373b => {
  { let v = 0x4e06e0u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x413749); f_00406790(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41375a); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x413781); f_00407100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x7u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x4137a0); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x6u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4137bf; continue; }
  pc = 0x4137b6; continue;
 }
 0x4137b6 => {
  cpu.push(0x4137bb); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x4137bf; continue;
 }
 0x4137bf => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4137d8); f_00432bc0(cpu);
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x4137df); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u8 = 0x8u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4138b5; continue; }
  pc = 0x4137f8; continue;
 }
 0x4137f8 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x500a98u32; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x413859; continue; }
  pc = 0x41380b; continue;
 }
 0x41380b => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x413826); f_00441d00(cpu);
  { let v: u32 = 0x500a98u32; cpu.edi = v; }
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
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x413872; continue;
 }
 0x413859 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x413864); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x413872; continue;
 }
 0x413872 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x9u8; cpu.w8(0x158u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41388b); f_00405840(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0xau8; cpu.w8(0x15cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4138a4); f_00405cc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x8u8; cpu.w8(0x158u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4138b3); f_00413c20(cpu);
  pc = 0x4138b7; continue;
 }
 0x4138b5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4138b7; continue;
 }
 0x4138b7 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x6u8; cpu.w8(0x150u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  cpu.push(0x4138cc); f_004ace60(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x4138e5; continue; }
  pc = 0x4138dc; continue;
 }
 0x4138dc => {
  cpu.push(0x4138e1); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x4138e5; continue;
 }
 0x4138e5 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x4135a9; continue; }
  pc = 0x413905; continue;
 }
 0x413905 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x413909; continue;
 }
 0x413909 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41390f); f_00431580(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41392a); f_00431210(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x413baf; continue; }
  pc = 0x413941; continue;
 }
 0x413941 => {
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x413945; continue;
 }
 0x413945 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x413956); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = 0xbu8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4139be; continue; }
  pc = 0x413975; continue;
 }
 0x413975 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x413992); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4139db; continue;
 }
 0x4139be => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4139cb); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4139db; continue;
 }
 0x4139db => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0xcu8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x4139f7); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0xbu8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x413a10; continue; }
  pc = 0x413a0b; continue;
 }
 0x413a0b => {
  cpu.push(0x413a10); f_004053c0(cpu);
  pc = 0x413a10; continue;
 }
 0x413a10 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x413a24); f_00414210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0xdu8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x413a43); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0xbu8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x413a62; continue; }
  pc = 0x413a59; continue;
 }
 0x413a59 => {
  cpu.push(0x413a5e); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x413a62; continue;
 }
 0x413a62 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x413a7b); f_00432bc0(cpu);
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x413a82); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u8 = 0xeu8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x413b5b; continue; }
  pc = 0x413a9b; continue;
 }
 0x413a9b => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x413afc; continue; }
  pc = 0x413aad; continue;
 }
 0x413aad => {
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x413aca); f_00441d00(cpu);
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.edi = v; }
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
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x413b15; continue;
 }
 0x413afc => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x413b07); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x413b15; continue;
 }
 0x413b15 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xccu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0xfu8; cpu.w8(0x158u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x413b31); f_00405840(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x10u8; cpu.w8(0x15cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x413b4a); f_00405cc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0xeu8; cpu.w8(0x158u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x413b59); f_00413c20(cpu);
  pc = 0x413b5d; continue;
 }
 0x413b5b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x413b5d; continue;
 }
 0x413b5d => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0xbu8; cpu.w8(0x150u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x413b72); f_004ace60(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x413b8b; continue; }
  pc = 0x413b82; continue;
 }
 0x413b82 => {
  cpu.push(0x413b87); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x413b8b; continue;
 }
 0x413b8b => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x413945; continue; }
  pc = 0x413bab; continue;
 }
 0x413bab => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x413baf; continue;
 }
 0x413baf => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x413bb5); f_00431580(cpu);
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x413bd6); f_0049f550(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x413bef; continue; }
  pc = 0x413be6; continue;
 }
 0x413be6 => {
  cpu.push(0x413beb); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x413bef; continue;
 }
 0x413bef => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x413c03); f_0049a0c0(cpu);
  { let v: u32 = cpu.r32(0x144u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x140u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00413c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x413c20); }
 let mut pc: u32 = 0x413c20;
 loop { match pc {
 0x413c20 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d15ceu32; cpu.push(v); }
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
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x4add40u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d546cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x413c65); f_004c2140(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x4d54e4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x3u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x413c9a; continue; }
  pc = 0x413c86; continue;
 }
 0x413c86 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x413c9a; continue; }
  pc = 0x413c8a; continue;
 }
 0x413c8a => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x413c91); f_004053b0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x413c97); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413c9a; continue;
 }
 0x413c9a => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x413ccb; continue; }
  pc = 0x413cb3; continue;
 }
 0x413cb3 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x413ccb; continue; }
  pc = 0x413cb7; continue;
 }
 0x413cb7 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x413cbe); f_004053b0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x413cc4); f_004c2085(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413ccb; continue;
 }
 0x413ccb => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x413cfd; continue; }
  pc = 0x413ce5; continue;
 }
 0x413ce5 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x413cfd; continue; }
  pc = 0x413ce9; continue;
 }
 0x413ce9 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x413cf0); f_004053b0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x413cf6); f_004c2085(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413cfd; continue;
 }
 0x413cfd => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x413d26; continue; }
  pc = 0x413d09; continue;
 }
 0x413d09 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.sf { pc = 0x413d26; continue; }
  pc = 0x413d12; continue;
 }
 0x413d12 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x413d19); f_004053b0(cpu);
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x413d1f); f_004c2085(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413d26; continue;
 }
 0x413d26 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u8 = 0x0u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x413d4a; continue; }
  pc = 0x413d2f; continue;
 }
 0x413d2f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x413d4a; continue; }
  pc = 0x413d38; continue;
 }
 0x413d38 => {
  cpu.push(0x413d3d); f_004053b0(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x413d47); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413d4a; continue;
 }
 0x413d4a => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x413d68; continue; }
  pc = 0x413d56; continue;
 }
 0x413d56 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  if !cpu.sf { pc = 0x413d68; continue; }
  pc = 0x413d5f; continue;
 }
 0x413d5f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x413d68); f_00405520(cpu);
  pc = 0x413d68; continue;
 }
 0x413d68 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00413d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x413d80); }
 let mut pc: u32 = 0x413d80;
 loop { match pc {
 0x413d80 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.ecx))); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00413db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x413db0); }
 let mut pc: u32 = 0x413db0;
 loop { match pc {
 0x413db0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d15f8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x413ddb); f_004adbe0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x413dea); cpu.call(t);
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x413df7); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x413e08; continue; }
  pc = 0x413dff; continue;
 }
 0x413dff => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x413e08; continue; }
  pc = 0x413e04; continue;
 }
 0x413e04 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  pc = 0x413e0d; continue;
 }
 0x413e08 => {
  { let v: u32 = 0x500a9cu32; cpu.ecx = v; }
  pc = 0x413e0d; continue;
 }
 0x413e0d => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x5bu8); }
  if cpu.zf { pc = 0x413f40; continue; }
  pc = 0x413e16; continue;
 }
 0x413e16 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x413e1f); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x413e30; continue; }
  pc = 0x413e27; continue;
 }
 0x413e27 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x413e30; continue; }
  pc = 0x413e2c; continue;
 }
 0x413e2c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  pc = 0x413e35; continue;
 }
 0x413e30 => {
  { let v: u32 = 0x500a9cu32; cpu.ecx = v; }
  pc = 0x413e35; continue;
 }
 0x413e35 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x2eu8); }
  if cpu.zf { pc = 0x413f40; continue; }
  pc = 0x413e3e; continue;
 }
 0x413e3e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x413e51); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x413e72); f_00414210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x413ead; continue; }
  pc = 0x413e99; continue;
 }
 0x413e99 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x413ead; continue; }
  pc = 0x413e9d; continue;
 }
 0x413e9d => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x413ea4); f_004053b0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x413eaa); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413ead; continue;
 }
 0x413ead => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x413eed; continue; }
  pc = 0x413ec0; continue;
 }
 0x413ec0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x413ee5; continue; }
  pc = 0x413ed1; continue;
 }
 0x413ed1 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x413ee5; continue; }
  pc = 0x413ed5; continue;
 }
 0x413ed5 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x413edc); f_004053b0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x413ee2); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413ee5; continue;
 }
 0x413ee5 => {
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x413eed; continue;
 }
 0x413eed => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.push(0x413f00); cpu.call(t);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x0u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x413f3c; continue; }
  pc = 0x413f0f; continue;
 }
 0x413f0f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x413f34; continue; }
  pc = 0x413f20; continue;
 }
 0x413f20 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x413f34; continue; }
  pc = 0x413f24; continue;
 }
 0x413f24 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x413f2b); f_004053b0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x413f31); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413f34; continue;
 }
 0x413f34 => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x413f3c; continue;
 }
 0x413f3c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x413f40; continue;
 }
 0x413f40 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x413f71; continue; }
  pc = 0x413f4c; continue;
 }
 0x413f4c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x413f71; continue; }
  pc = 0x413f5d; continue;
 }
 0x413f5d => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x413f71; continue; }
  pc = 0x413f61; continue;
 }
 0x413f61 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x413f68); f_004053b0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x413f6e); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x413f71; continue;
 }
 0x413f71 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00413f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x413f90); }
 let mut pc: u32 = 0x413f90;
 loop { match pc {
 0x413f90 => {
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00413fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x413fa0); }
 let mut pc: u32 = 0x413fa0;
 loop { match pc {
 0x413fa0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1638u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x413fcd); f_004adbe0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x413fdc); cpu.call(t);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x413fe9); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x413ffa; continue; }
  pc = 0x413ff1; continue;
 }
 0x413ff1 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x413ffa; continue; }
  pc = 0x413ff6; continue;
 }
 0x413ff6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x413fff; continue;
 }
 0x413ffa => {
  { let v: u32 = 0x500a9cu32; cpu.eax = v; }
  pc = 0x413fff; continue;
 }
 0x413fff => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5bu8); }
  if !cpu.zf { pc = 0x4140f0; continue; }
  pc = 0x414008; continue;
 }
 0x414008 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414019); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffeu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41404d); f_00405cc0(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x414056); f_00405ce0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x414085; continue; }
  pc = 0x41407a; continue;
 }
 0x41407a => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x414085; continue; }
  pc = 0x41407e; continue;
 }
 0x41407e => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x414085); f_00405520(cpu);
  pc = 0x414085; continue;
 }
 0x414085 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x4140b4; continue; }
  pc = 0x414098; continue;
 }
 0x414098 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4140b4; continue; }
  pc = 0x4140a9; continue;
 }
 0x4140a9 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x4140b4; continue; }
  pc = 0x4140ad; continue;
 }
 0x4140ad => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4140b4); f_00405520(cpu);
  pc = 0x4140b4; continue;
 }
 0x4140b4 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x4140d5); f_00413280(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x4141d2; continue; }
  pc = 0x4140e6; continue;
 }
 0x4140e6 => {
  cpu.push(0x4140eb); f_004053c0(cpu);
  pc = 0x4141d2; continue;
 }
 0x4140f0 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4140f9); f_00441c70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x41410a; continue; }
  pc = 0x414101; continue;
 }
 0x414101 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x41410a; continue; }
  pc = 0x414106; continue;
 }
 0x414106 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x41410f; continue;
 }
 0x41410a => {
  { let v: u32 = 0x500a9cu32; cpu.eax = v; }
  pc = 0x41410f; continue;
 }
 0x41410f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2eu8); }
  if !cpu.zf { pc = 0x414120; continue; }
  pc = 0x414114; continue;
 }
 0x414114 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x41411b); f_004130f0(cpu);
  pc = 0x4141d2; continue;
 }
 0x414120 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414131); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u8 = 0x3u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414153); f_00414210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x41416f); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41418e; continue; }
  pc = 0x414181; continue;
 }
 0x414181 => {
  cpu.push(0x414186); f_004053c0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x41418e; continue;
 }
 0x41418e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x4141a1); cpu.call(t);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4141d2; continue; }
  pc = 0x4141ae; continue;
 }
 0x4141ae => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4141ca; continue; }
  pc = 0x4141bf; continue;
 }
 0x4141bf => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4141ca; continue; }
  pc = 0x4141c3; continue;
 }
 0x4141c3 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x4141ca); f_00405520(cpu);
  pc = 0x4141ca; continue;
 }
 0x4141ca => {
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x4141d2; continue;
 }
 0x4141d2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4141e7; continue; }
  pc = 0x4141e2; continue;
 }
 0x4141e2 => {
  cpu.push(0x4141e7); f_004053c0(cpu);
  pc = 0x4141e7; continue;
 }
 0x4141e7 => {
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
pub fn f_00414200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414200); }
 let mut pc: u32 = 0x414200;
 loop { match pc {
 0x414200 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x662f90u32; cpu.push(v); }
  cpu.push(0x41420e); f_0040a690(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414210); }
 let mut pc: u32 = 0x414210;
 loop { match pc {
 0x414210 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d166fu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x414253; continue; }
  pc = 0x41424e; continue;
 }
 0x41424e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x414255; continue;
 }
 0x414253 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x414255; continue;
 }
 0x414255 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x414264; continue; }
  pc = 0x41425f; continue;
 }
 0x41425f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x414266; continue;
 }
 0x414264 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x414266; continue;
 }
 0x414266 => {
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x414277); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4142fc; continue; }
  pc = 0x4142cf; continue;
 }
 0x4142cf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4142fc; continue; }
  pc = 0x4142e0; continue;
 }
 0x4142e0 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4142fc; continue; }
  pc = 0x4142e4; continue;
 }
 0x4142e4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4142f3; continue; }
  pc = 0x4142ea; continue;
 }
 0x4142ea => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4142f0); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4142f3; continue;
 }
 0x4142f3 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4142f9); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4142fc; continue;
 }
 0x4142fc => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414310); }
 let mut pc: u32 = 0x414310;
 loop { match pc {
 0x414310 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x414318); f_00437a70(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x414328; continue; }
  pc = 0x41431f; continue;
 }
 0x41431f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x414325); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x414328; continue;
 }
 0x414328 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414330); }
 let mut pc: u32 = 0x414330;
 loop { match pc {
 0x414330 => {
  cpu.push(0x414335); f_00414340(cpu);
  pc = 0x414360; continue;
 }
 0x414360 => {
  { let v = 0x414370u32; cpu.push(v); }
  cpu.push(0x41436a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414340); }
 let mut pc: u32 = 0x414340;
 loop { match pc {
 0x414340 => {
  { let v = 0x4e072cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0720u32; cpu.push(v); }
  { let v: u32 = 0x501a38u32; cpu.ecx = v; }
  cpu.push(0x41435a); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414370); }
 let mut pc: u32 = 0x414370;
 loop { match pc {
 0x414370 => {
  { let v: u32 = 0x501a38u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414380); }
 let mut pc: u32 = 0x414380;
 loop { match pc {
 0x414380 => {
  cpu.push(0x414385); f_00414390(cpu);
  pc = 0x4143b0; continue;
 }
 0x4143b0 => {
  { let v = 0x4143c0u32; cpu.push(v); }
  cpu.push(0x4143ba); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414390); }
 let mut pc: u32 = 0x414390;
 loop { match pc {
 0x414390 => {
  { let v = 0x4e075cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0750u32; cpu.push(v); }
  { let v: u32 = 0x501a88u32; cpu.ecx = v; }
  cpu.push(0x4143aa); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004143c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4143c0); }
 let mut pc: u32 = 0x4143c0;
 loop { match pc {
 0x4143c0 => {
  { let v: u32 = 0x501a88u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004143d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4143d0); }
 let mut pc: u32 = 0x4143d0;
 loop { match pc {
 0x4143d0 => {
  cpu.push(0x4143d5); f_004143e0(cpu);
  pc = 0x414400; continue;
 }
 0x414400 => {
  { let v = 0x414410u32; cpu.push(v); }
  cpu.push(0x41440a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004143e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4143e0); }
 let mut pc: u32 = 0x4143e0;
 loop { match pc {
 0x4143e0 => {
  { let v = 0x4e078cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4e0780u32; cpu.push(v); }
  { let v: u32 = 0x501b08u32; cpu.ecx = v; }
  cpu.push(0x4143fa); f_004360b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414410); }
 let mut pc: u32 = 0x414410;
 loop { match pc {
 0x414410 => {
  { let v: u32 = 0x501b08u32; cpu.ecx = v; }
  f_00436830(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414420); }
 let mut pc: u32 = 0x414420;
 loop { match pc {
 0x414420 => {
  cpu.push(0x414425); f_00414430(cpu);
  pc = 0x414460; continue;
 }
 0x414460 => {
  { let v = 0x414470u32; cpu.push(v); }
  cpu.push(0x41446a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414430); }
 let mut pc: u32 = 0x414430;
 loop { match pc {
 0x414430 => {
  { let v = 0x19cu32; cpu.push(v); }
  { let v = 0x414490u32; cpu.push(v); }
  { let v = 0x4e06f0u32; cpu.push(v); }
  { let v = 0x4e07c4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e07b0u32; cpu.push(v); }
  { let v: u32 = 0x501ad8u32; cpu.ecx = v; }
  cpu.push(0x414455); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414470); }
 let mut pc: u32 = 0x414470;
 loop { match pc {
 0x414470 => {
  { let v: u8 = cpu.r8(0x501a30u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41448e; continue; }
  pc = 0x41447c; continue;
 }
 0x41447c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x501a30u32, v); }
  { let v: u32 = 0x501ad8u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x41448e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4243d0 => {
  { let v: u32 = cpu.r32(0x504248u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x4243dc; continue;
 }
 0x4243dc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x424401; continue;
 }
 0x424401 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x424413; continue; }
  pc = 0x424406; continue;
 }
 0x424406 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  pc = 0x424413; continue;
 }
 0x424413 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x424401; continue; }
  pc = 0x42441a; continue;
 }
 0x42441a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x424431; continue; }
  pc = 0x424421; continue;
 }
 0x424421 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x424427); f_004c2085(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x424431; continue;
 }
 0x424431 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414490); }
 let mut pc: u32 = 0x414490;
 loop { match pc {
 0x414490 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d168bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x19cu32; cpu.push(v); }
  cpu.push(0x4144b0); f_00424780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4144d9; continue; }
  pc = 0x4144c3; continue;
 }
 0x4144c3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x4144ca); f_00414500(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4144d9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004144f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4144f0); }
 let mut pc: u32 = 0x4144f0;
 loop { match pc {
 0x4144f0 => {
  { let v: u32 = 0x501ad8u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414500); }
 let mut pc: u32 = 0x414500;
 loop { match pc {
 0x414500 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d16a8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414522); f_004ac830(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x9b2ad8u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d54f4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x41453e); f_0049e800(cpu);
  { let v = 0x9b2d10u32; cpu.push(v); }
  { let v = 0x9b2d10u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x414550); f_0041af60(cpu);
  { let v = 0x9b2cc0u32; cpu.push(v); }
  { let v = 0x9b2cc0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x414562); f_0041af60(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41456b); f_0049f360(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414580); }
 let mut pc: u32 = 0x414580;
 loop { match pc {
 0x414580 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x414588); f_00414650(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x414598; continue; }
  pc = 0x41458f; continue;
 }
 0x41458f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x414595); f_004247c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x414598; continue;
 }
 0x414598 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004145a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4145a0); }
 let mut pc: u32 = 0x4145a0;
 loop { match pc {
 0x4145a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d16d6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4145f1; continue; }
  pc = 0x4145d2; continue;
 }
 0x4145d2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4145e7); f_004c21c2(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4145ed); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4145f1; continue;
 }
 0x4145f1 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x174u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x178u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x17cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x168u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41461a; continue; }
  pc = 0x414611; continue;
 }
 0x414611 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x414617); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41461a; continue;
 }
 0x41461a => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x168u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x170u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41463b); f_0049d760(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414650); }
 let mut pc: u32 = 0x414650;
 loop { match pc {
 0x414650 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d16f6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d54f4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4146a7; continue; }
  pc = 0x414688; continue;
 }
 0x414688 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41469d); f_004c21c2(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4146a3); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x4146a7; continue;
 }
 0x4146a7 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x174u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x178u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x17cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x168u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4146d0; continue; }
  pc = 0x4146c7; continue;
 }
 0x4146c7 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4146cd); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4146d0; continue;
 }
 0x4146d0 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x168u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x170u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4146f1); f_0049d760(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414710); }
 let mut pc: u32 = 0x414710;
 loop { match pc {
 0x414710 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x41471c); f_004ad1a0(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x414728); f_004a01a0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5548u32); cpu.set_st(0, v); }
  cpu.push(0x414742); f_004c22b8(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4e07ecu32; cpu.push(v); }
  cpu.push(0x414758); f_00405840(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41475f); f_004ad010(cpu);
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5544u32); cpu.set_st(0, v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x414772); f_004c22b8(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4e07dcu32; cpu.push(v); }
  cpu.push(0x414786); f_00405840(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41478d); f_004ad010(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = 0x4e07d0u32; cpu.push(v); }
  cpu.push(0x4147a5); f_00405840(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4147ac); f_004ad010(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x4147b7); f_00498c10(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4147be); f_004147d0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004147d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4147d0); }
 let mut pc: u32 = 0x4147d0;
 loop { match pc {
 0x4147d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d179du32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x118u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v = 0x4e0804u32; cpu.push(v); }
  { let v = 0x4e0800u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414804); f_0042eba0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.push(0x414810); cpu.call(t);
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x500a98u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x414820); f_00431210(cpu);
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x414cf6; continue; }
  pc = 0x414839; continue;
 }
 0x414839 => {
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  pc = 0x41483d; continue;
 }
 0x41483d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41484e); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x138u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41486e); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x138u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41488f); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x4148fa; continue; }
  pc = 0x4148ad; continue;
 }
 0x4148ad => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4148ca); f_00441d00(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x414916; continue;
 }
 0x4148fa => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x414907); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x414916; continue;
 }
 0x414916 => {
  { let v: u32 = 0x4df964u32; cpu.edx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41497b; continue; }
  pc = 0x41492b; continue;
 }
 0x41492b => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x414948); f_00441d00(cpu);
  { let v: u32 = 0x4df964u32; cpu.edi = v; }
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
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x414997; continue;
 }
 0x41497b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x414988); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x414997; continue;
 }
 0x414997 => {
  { let v: u32 = 0x4e07f8u32; cpu.edx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4149fc; continue; }
  pc = 0x4149ac; continue;
 }
 0x4149ac => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4149c9); f_00441d00(cpu);
  { let v: u32 = 0x4e07f8u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x414a18; continue;
 }
 0x4149fc => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x414a09); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x414a18; continue;
 }
 0x414a18 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x5u8; cpu.w8(0x13cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414a34); f_00414210(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x13cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x414a4c); f_00414210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x7u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x414a6b); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x414a8a; continue; }
  pc = 0x414a81; continue;
 }
 0x414a81 => {
  cpu.push(0x414a86); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x414a8a; continue;
 }
 0x414a8a => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x414aa3; continue; }
  pc = 0x414a9a; continue;
 }
 0x414a9a => {
  cpu.push(0x414a9f); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  pc = 0x414aa3; continue;
 }
 0x414aa3 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x414abc; continue; }
  pc = 0x414ab3; continue;
 }
 0x414ab3 => {
  cpu.push(0x414ab8); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x414abc; continue;
 }
 0x414abc => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x414ad5; continue; }
  pc = 0x414acc; continue;
 }
 0x414acc => {
  cpu.push(0x414ad1); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x414ad5; continue;
 }
 0x414ad5 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x414aea; continue; }
  pc = 0x414ae5; continue;
 }
 0x414ae5 => {
  cpu.push(0x414aea); f_004053c0(cpu);
  pc = 0x414aea; continue;
 }
 0x414aea => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x414afe); f_004302c0(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x414b5f; continue; }
  pc = 0x414b09; continue;
 }
 0x414b09 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x414b22; continue; }
  pc = 0x414b19; continue;
 }
 0x414b19 => {
  cpu.push(0x414b1e); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x414b22; continue;
 }
 0x414b22 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x414b3a; continue; }
  pc = 0x414b31; continue;
 }
 0x414b31 => {
  cpu.push(0x414b36); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x414b3a; continue;
 }
 0x414b3a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x130u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x414cd2; continue; }
  pc = 0x414b51; continue;
 }
 0x414b51 => {
  cpu.push(0x414b56); f_004053c0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x414cd2; continue;
 }
 0x414b5f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x64u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0xc8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x414b6f); f_00430a00(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x414b79); f_0042ffa0(cpu);
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x10624dd3u32; cpu.eax = v; }
  { let v = cpu.ecx; cpu.imul32(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x414b9b); f_004063b0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x8u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x414bb7); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x2u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414bce); f_0049a0c0(cpu);
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x414bdc); f_004063b0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x9u8; cpu.w8(0x134u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414bee); f_00406cc0(cpu);
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414bff); f_0049a0c0(cpu);
  { let v = 0x14u32; cpu.push(v); }
  cpu.push(0x414c06); f_004c2090(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u8 = 0xau8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x414c8b; continue; }
  pc = 0x414c1b; continue;
 }
 0x414c1b => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xecu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x414c2f); f_00405840(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0xbu8; cpu.w8(0x13cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414c48); f_00405cc0(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0xcu8; cpu.w8(0x140u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414c61); f_00405cc0(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0xdu8; cpu.w8(0x144u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414c7a); f_00405840(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0xau8; cpu.w8(0x140u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414c89); f_00414d40(cpu);
  pc = 0x414c8d; continue;
 }
 0x414c8b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x414c8d; continue;
 }
 0x414c8d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x134u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414c9d); f_004ace60(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414cae); f_0049a0c0(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x130u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414cbe); f_0049a0c0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x130u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414cd2); f_0049a0c0(cpu);
  pc = 0x414cd2; continue;
 }
 0x414cd2 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x41483d; continue; }
  pc = 0x414cf2; continue;
 }
 0x414cf2 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x414cf6; continue;
 }
 0x414cf6 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x414cfc); f_00431580(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x414d08); f_004ad9e0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x40u32.wrapping_add(cpu.edx)); cpu.push(0x414d11); cpu.call(t);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x414d19); f_00415390(cpu);
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x124u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414d40); }
 let mut pc: u32 = 0x414d40;
 loop { match pc {
 0x414d40 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d17e6u32; cpu.push(v); }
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
  { let v = 0x49a0c0u32; cpu.push(v); }
  { let v = 0x4add40u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x3u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4d546cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x414d85); f_004c2140(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x4d554cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x4u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  if !cpu.sf { pc = 0x414dba; continue; }
  pc = 0x414da6; continue;
 }
 0x414da6 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x414dba; continue; }
  pc = 0x414daa; continue;
 }
 0x414daa => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x414db1); f_004053b0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x414db7); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x414dba; continue;
 }
 0x414dba => {
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x414dde; continue; }
  pc = 0x414dd3; continue;
 }
 0x414dd3 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x414dde; continue; }
  pc = 0x414dd7; continue;
 }
 0x414dd7 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x414dde); f_00405520(cpu);
  pc = 0x414dde; continue;
 }
 0x414dde => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x414e07; continue; }
  pc = 0x414df8; continue;
 }
 0x414df8 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x414e07; continue; }
  pc = 0x414dfc; continue;
 }
 0x414dfc => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x414e03); f_00405520(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x414e07; continue;
 }
 0x414e07 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x414e30; continue; }
  pc = 0x414e21; continue;
 }
 0x414e21 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x414e30; continue; }
  pc = 0x414e25; continue;
 }
 0x414e25 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x414e2c); f_00405520(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x414e30; continue;
 }
 0x414e30 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x2u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x414e52; continue; }
  pc = 0x414e3c; continue;
 }
 0x414e3c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.sf { pc = 0x414e52; continue; }
  pc = 0x414e45; continue;
 }
 0x414e45 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x414e4e); f_00405520(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x414e52; continue;
 }
 0x414e52 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u8 = 0x1u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x414e71; continue; }
  pc = 0x414e5b; continue;
 }
 0x414e5b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x414e71; continue; }
  pc = 0x414e64; continue;
 }
 0x414e64 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x414e6d); f_00405520(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x414e71; continue;
 }
 0x414e71 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x0u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x414e8c; continue; }
  pc = 0x414e7a; continue;
 }
 0x414e7a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  if !cpu.sf { pc = 0x414e8c; continue; }
  pc = 0x414e83; continue;
 }
 0x414e83 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x414e8c); f_00405520(cpu);
  pc = 0x414e8c; continue;
 }
 0x414e8c => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x414eaa; continue; }
  pc = 0x414e98; continue;
 }
 0x414e98 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  if !cpu.sf { pc = 0x414eaa; continue; }
  pc = 0x414ea1; continue;
 }
 0x414ea1 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x414eaa); f_00405520(cpu);
  pc = 0x414eaa; continue;
 }
 0x414eaa => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414ed0); }
 let mut pc: u32 = 0x414ed0;
 loop { match pc {
 0x414ed0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414ee0); }
 let mut pc: u32 = 0x414ee0;
 loop { match pc {
 0x414ee0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x414ef0); f_004c2486(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00414f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x414f00); }
 let mut pc: u32 = 0x414f00;
 loop { match pc {
 0x414f00 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1837u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x40u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x414f35); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x41532a; continue; }
  pc = 0x414f53; continue;
 }
 0x414f53 => {
  pc = cpu.r32(0x41536cu32.wrapping_add(cpu.edi.wrapping_mul(4))); continue;
 }
 0x414f5a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x414f6e); f_004053c0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x41532a; continue;
 }
 0x414f7b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x414f86); f_004c2486(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = 0x91a2b3c5u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.imul32(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.sar32(cpu.edx, 11u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x4df4d4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x414fb5); f_004c20ee(cpu);
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x6cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x414fd7); f_00441d00(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x64u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x2u8; cpu.w8(0x5cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41501a); f_004068b0(cpu);
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x415034; continue; }
  pc = 0x415027; continue;
 }
 0x415027 => {
  cpu.push(0x41502c); f_004053c0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  pc = 0x415034; continue;
 }
 0x415034 => {
  { let v = 0x4e0808u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x415042); f_00406790(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v: u32 = 0x88888889u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.imul32(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 5u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 31u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x415114; continue; }
  pc = 0x415074; continue;
 }
 0x415074 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x4df4d4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41508c); f_004c20ee(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4150ae); f_00441d00(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edi = v; }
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
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x3u8; cpu.w8(0x5cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4150f1); f_004068b0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4151b9; continue; }
  pc = 0x415102; continue;
 }
 0x415102 => {
  cpu.push(0x415107); f_004053c0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x4151b9; continue;
 }
 0x415114 => {
  { let v = 0x4df958u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x415122); f_00406790(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4df4d4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41513a); f_004c20ee(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x41515c); f_00441d00(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x4u8; cpu.w8(0x5cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41519f); f_004068b0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4151b9; continue; }
  pc = 0x4151ac; continue;
 }
 0x4151ac => {
  cpu.push(0x4151b1); f_004053c0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x4151b9; continue;
 }
 0x4151b9 => {
  { let v = 0x4e0808u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x4151c7); f_00406790(cpu);
  { let v: u32 = cpu.imul2_32(cpu.ebx, 0xffffffc4u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x9u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x415269; continue; }
  pc = 0x4151d5; continue;
 }
 0x4151d5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4df4d4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4151ed); f_004c20ee(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x41520f); f_00441d00(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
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
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x41524e); f_004068b0(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41532a; continue; }
  pc = 0x41525f; continue;
 }
 0x41525f => {
  cpu.push(0x415264); f_004053c0(cpu);
  pc = 0x41532a; continue;
 }
 0x415269 => {
  { let v = 0x4df958u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x415277); f_00406790(cpu);
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x4df4d4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x41528f); f_004c20ee(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4152b1); f_00441d00(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x6u8; cpu.w8(0x5cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4152f0); f_004068b0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x41532a; continue; }
  pc = 0x4152fd; continue;
 }
 0x4152fd => {
  cpu.push(0x415302); f_004053c0(cpu);
  pc = 0x41532a; continue;
 }
 0x415304 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41530f); f_004c2486(cpu);
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x41531d); f_004c264c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x41532a); f_00406d20(cpu);
  pc = 0x41532a; continue;
 }
 0x41532a => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x415355; continue; }
  pc = 0x415350; continue;
 }
 0x415350 => {
  cpu.push(0x415355); f_004053c0(cpu);
  pc = 0x415355; continue;
 }
 0x415355 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x4cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415380); }
 let mut pc: u32 = 0x415380;
 loop { match pc {
 0x415380 => {
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415390); }
 let mut pc: u32 = 0x415390;
 loop { match pc {
 0x415390 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1858u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x415429; continue; }
  pc = 0x4153bc; continue;
 }
 0x4153bc => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4153c2); f_004adbe0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x4153d0); cpu.call(t);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x4e0840u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4153e1); f_0042eba0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x415435; continue; }
  pc = 0x4153f2; continue;
 }
 0x4153f2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x41541f; continue; }
  pc = 0x415403; continue;
 }
 0x415403 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x41541f; continue; }
  pc = 0x415407; continue;
 }
 0x415407 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x415416; continue; }
  pc = 0x41540d; continue;
 }
 0x41540d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x415413); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x415416; continue;
 }
 0x415416 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x41541c); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41541f; continue;
 }
 0x41541f => {
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x415435; continue;
 }
 0x415429 => {
  { let v: u32 = 0x4e081cu32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x415435; continue;
 }
 0x415435 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4e080cu32; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x41549c; continue; }
  pc = 0x41544a; continue;
 }
 0x41544a => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x415465); f_00441d00(cpu);
  { let v: u32 = 0x4e080cu32; cpu.edi = v; }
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x4154b5; continue;
 }
 0x41549c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x4154a7); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x4154b5; continue;
 }
 0x4154b5 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x4154bc); f_0049e510(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x41558c; continue; }
  pc = 0x4154c6; continue;
 }
 0x4154c6 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x415519; continue; }
  pc = 0x4154ce; continue;
 }
 0x4154ce => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4154eb); f_00441d00(cpu);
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
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x415536; continue;
 }
 0x415519 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x415526); f_00441d00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x415536; continue;
 }
 0x415536 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x9b0e50u32; cpu.ecx = v; }
  cpu.push(0x415549); f_00499270(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x118u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x41558c; continue; }
  pc = 0x41555f; continue;
 }
 0x41555f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x41558c; continue; }
  pc = 0x415570; continue;
 }
 0x415570 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x41558c; continue; }
  pc = 0x415574; continue;
 }
 0x415574 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x415583; continue; }
  pc = 0x41557a; continue;
 }
 0x41557a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x415580); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x415583; continue;
 }
 0x415583 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x415589); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x41558c; continue;
 }
 0x41558c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004155b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4155b0); }
 let mut pc: u32 = 0x4155b0;
 loop { match pc {
 0x4155b0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d1878u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x415642; continue; }
  pc = 0x4155d3; continue;
 }
 0x4155d3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4155d9); f_004adbe0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x4155e7); cpu.call(t);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4155fb); f_0042ec50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x415605); f_004147d0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x415642; continue; }
  pc = 0x415615; continue;
 }
 0x415615 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x415642; continue; }
  pc = 0x415626; continue;
 }
 0x415626 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x415642; continue; }
  pc = 0x41562a; continue;
 }
 0x41562a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x415639; continue; }
  pc = 0x415630; continue;
 }
 0x415630 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x415636); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x415639; continue;
 }
 0x415639 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x41563f); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x415642; continue;
 }
 0x415642 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415660); }
 let mut pc: u32 = 0x415660;
 loop { match pc {
 0x415660 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x84u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4156e2; continue; }
  pc = 0x415671; continue;
 }
 0x415671 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x415677); f_004adbe0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x415685); cpu.call(t);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4e0844u32; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4156a0); f_0043de20(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4156aa); f_0042c460(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4156e2; continue; }
  pc = 0x4156b5; continue;
 }
 0x4156b5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x4156e2; continue; }
  pc = 0x4156c6; continue;
 }
 0x4156c6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4156e2; continue; }
  pc = 0x4156ca; continue;
 }
 0x4156ca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4156d9; continue; }
  pc = 0x4156d0; continue;
 }
 0x4156d0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4156d6); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4156d9; continue;
 }
 0x4156d9 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4156df); f_004c2085(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4156e2; continue;
 }
 0x4156e2 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x84u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004156f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4156f0); }
 let mut pc: u32 = 0x4156f0;
 loop { match pc {
 0x4156f0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4e0780u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x4156ff); f_0042c540(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x415709); f_004147d0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415710); }
 let mut pc: u32 = 0x415710;
 loop { match pc {
 0x415710 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x8cu32); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if !cpu.zf { pc = 0x415730; continue; }
  pc = 0x41571f; continue;
 }
 0x41571f => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x415726); f_004155b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x415730 => {
  { cpu.sub32(cpu.eax, 0xdu32); }
  if !cpu.zf { pc = 0x415748; continue; }
  pc = 0x415735; continue;
 }
 0x415735 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41573e); f_00415660(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x415748 => {
  { cpu.sub32(cpu.eax, 0x84u32); }
  if !cpu.zf { pc = 0x415760; continue; }
  pc = 0x41574f; continue;
 }
 0x41574f => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x415794; continue; }
  pc = 0x41575a; continue;
 }
 0x41575a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x41577c; continue;
 }
 0x415760 => {
  { cpu.sub32(cpu.eax, 0x85u32); }
  if !cpu.zf { pc = 0x41579b; continue; }
  pc = 0x415767; continue;
 }
 0x415767 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x44u32.wrapping_add(cpu.eax)); cpu.push(0x415774); cpu.call(t);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x415794; continue; }
  pc = 0x415778; continue;
 }
 0x415778 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x41577c; continue;
 }
 0x41577c => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x40u32.wrapping_add(cpu.edx)); cpu.push(0x415781); cpu.call(t);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x41578a); f_00415390(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x415794 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x41579b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4157a8); f_004af9a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004157b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4157b0); }
 let mut pc: u32 = 0x4157b0;
 loop { match pc {
 0x4157b0 => {
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004157c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4157c0); }
 let mut pc: u32 = 0x4157c0;
 loop { match pc {
 0x4157c0 => {
  cpu.push(0x4157c5); f_004157d0(cpu);
  pc = 0x415800; continue;
 }
 0x415800 => {
  { let v = 0x415810u32; cpu.push(v); }
  cpu.push(0x41580a); f_004c1bee(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004157d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4157d0); }
 let mut pc: u32 = 0x4157d0;
 loop { match pc {
 0x4157d0 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v = 0x415830u32; cpu.push(v); }
  { let v = 0x501bf0u32; cpu.push(v); }
  { let v = 0x4e06a0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4e0854u32; cpu.push(v); }
  { let v: u32 = 0x501bc0u32; cpu.ecx = v; }
  cpu.push(0x4157f2); f_004242c0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415810); }
 let mut pc: u32 = 0x415810;
 loop { match pc {
 0x415810 => {
  { let v: u8 = cpu.r8(0x501b59u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x41582e; continue; }
  pc = 0x41581c; continue;
 }
 0x41581c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x501b59u32, v); }
  { let v: u32 = 0x501bc0u32; cpu.ecx = v; }
  pc = 0x4243d0; continue;
 }
 0x41582e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4243d0 => {
  { let v: u32 = cpu.r32(0x504248u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x4243dc; continue;
 }
 0x4243dc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x42441a; continue; }
  pc = 0x424401; continue;
 }
 0x424401 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x424413; continue; }
  pc = 0x424406; continue;
 }
 0x424406 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x504248u32); cpu.ecx = v; }
  pc = 0x424413; continue;
 }
 0x424413 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x424401; continue; }
  pc = 0x42441a; continue;
 }
 0x42441a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x424431; continue; }
  pc = 0x424421; continue;
 }
 0x424421 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x424427); f_004c2085(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  pc = 0x424431; continue;
 }
 0x424431 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415830); }
 let mut pc: u32 = 0x415830;
 loop { match pc {
 0x415830 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x4d189bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x41584e); f_00424780(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x415870; continue; }
  pc = 0x415861; continue;
 }
 0x415861 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x415868); f_00412990(cpu);
  { let v: u32 = 0x4d53f8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x415870; continue;
 }
 0x415870 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00415880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x415880); }
 let mut pc: u32 = 0x415880;
 loop { match pc {
 0x415880 => {
  { let v: u32 = 0x501bc0u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
