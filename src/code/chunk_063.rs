#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_12001000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001000); }
 let mut pc: u32 = 0x12001000;
 loop { match pc {
 0x12001000 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1200110b; continue; }
  pc = 0x1200100f; continue;
 }
 0x1200100f => {
  pc = cpu.r32(0x1200111cu32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x12001016 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200102c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041118u32); cpu.set_st(0, v); }
  pc = 0x1200109c; continue;
 }
 0x12001045 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) / (cpu.r32(0x8u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041110u32); cpu.set_st(0, v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  pc = 0x1200109c; continue;
 }
 0x12001063 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12001076; continue; }
  pc = 0x12001074; continue;
 }
 0x12001074 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x12001076; continue;
 }
 0x12001076 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041118u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1200109c; continue; }
  pc = 0x12001094; continue;
 }
 0x12001094 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x12041108u32); cpu.fpush(v); }
  pc = 0x1200109c; continue;
 }
 0x1200109c => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120010bf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041118u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041100u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200110b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x12044240u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12001118); f_12022640(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200111c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200111c); }
 let mut pc: u32 = 0x1200111c;
 loop { match pc {
 0x1200111c => {
  { cpu.push(0x2b); }
  { let v: u8 = cpu.adc8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.adc8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.adc8(((cpu.ecx >> 8) as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)))); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.unimplemented(0x12001128, "Arpl");
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = cpu.adc8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.adc8(((cpu.ebx >> 8) as u8), cpu.r8(0x90120010u32.wrapping_add(cpu.edi))); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  f_12001140(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001140); }
 let mut pc: u32 = 0x12001140;
 loop { match pc {
 0x12001140 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.esi, 0x3feu32); }
  if cpu.zf { pc = 0x1200117d; continue; }
  pc = 0x1200114e; continue;
 }
 0x1200114e => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if cpu.zf { pc = 0x1200117d; continue; }
  pc = 0x1200115c; continue;
 }
 0x1200115c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12001171; continue; }
  pc = 0x12001162; continue;
 }
 0x12001162 => {
  { let v: u32 = 0x28u32.wrapping_add(cpu.edi); cpu.edx = v; }
  pc = 0x12001165; continue;
 }
 0x12001165 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), cpu.esi); }
  if cpu.zf { pc = 0x1200117d; continue; }
  pc = 0x12001169; continue;
 }
 0x12001169 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x12001165; continue; }
  pc = 0x12001171; continue;
 }
 0x12001171 => {
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x24u32.wrapping_add(cpu.eax))); cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  pc = 0x1200117d; continue;
 }
 0x1200117d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001180); }
 let mut pc: u32 = 0x12001180;
 loop { match pc {
 0x12001180 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x120011af; continue; }
  pc = 0x120011a9; continue;
 }
 0x120011a9 => {
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x120011b3; continue;
 }
 0x120011af => {
  { let v = cpu.st(0) / cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x120011b3; continue;
 }
 0x120011b3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  pc = 0x120011c3; continue;
 }
 0x120011c3 => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.eax, 0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.rf32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x120011c3; continue; }
  pc = 0x120011d5; continue;
 }
 0x120011d5 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120011e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120011e0); }
 let mut pc: u32 = 0x120011e0;
 loop { match pc {
 0x120011e0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xd4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xd8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x12001280; continue; }
  pc = 0x1200120d; continue;
 }
 0x1200120d => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = (cpu.r32(0x30u32.wrapping_add(cpu.edx)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350730u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1235073cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200127b; continue; }
  pc = 0x1200125c; continue;
 }
 0x1200125c => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v = 0x3f8020c5u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x12350758u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001278); f_12001180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1200127b; continue;
 }
 0x1200127b => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  pc = 0x12001280; continue;
 }
 0x12001280 => {
  { let v: u32 = cpu.r32(0x1235073cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12350730u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x120012c6; continue; }
  pc = 0x12001298; continue;
 }
 0x12001298 => {
  { let v: u32 = cpu.r32(0x12350758u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1235075cu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xa8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x12350760u32); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xacu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xb0u32.wrapping_add(cpu.esp), v); }
  pc = 0x120012c8; continue;
 }
 0x120012c6 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x120012c8; continue;
 }
 0x120012c8 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0xa8u32.wrapping_add(cpu.esp).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x24u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x120012de); f_12031fc0(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xacu32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  pc = 0x120012fa; continue;
 }
 0x120012fa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x60u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x64u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x18u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.ecx)); cpu.push(0x1200135e); cpu.call(t);
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x120013b3; continue; }
  pc = 0x1200136e; continue;
 }
 0x1200136e => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3feu32); }
  if cpu.zf { pc = 0x120013b3; continue; }
  pc = 0x1200137d; continue;
 }
 0x1200137d => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(0x18u32); cpu.edx = v; }
  { let v: u32 = 0x84u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.eax)); cpu.push(0x120013b0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  pc = 0x120013b3; continue;
 }
 0x120013b3 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x1200189d; continue; }
  pc = 0x120013c5; continue;
 }
 0x120013c5 => {
  { let v: u32 = cpu.r32(0xdcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x120013f5; continue; }
  pc = 0x120013cf; continue;
 }
 0x120013cf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x18u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x120013e4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1200180f; continue; }
  pc = 0x120013ef; continue;
 }
 0x120013ef => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  pc = 0x120013f5; continue;
 }
 0x120013f5 => {
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12001436; continue; }
  pc = 0x12001406; continue;
 }
 0x12001406 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  pc = 0x12001436; continue;
 }
 0x12001436 => {
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12001827; continue; }
  pc = 0x1200144b; continue;
 }
 0x1200144b => {
  { let v = cpu.rf32(0x8cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041168u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12001490; continue; }
  pc = 0x1200145f; continue;
 }
 0x1200145f => {
  { let v = cpu.rf32(0x8cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12001490; continue; }
  pc = 0x12001473; continue;
 }
 0x12001473 => {
  { let v: u32 = 0x84u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1200148b); f_12031f70(cpu);
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12001490; continue;
 }
 0x12001490 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1200149d); f_12001140(cpu);
  { let v = cpu.rf32(0x78u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.ebx, 0x5u32); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if (cpu.sf == cpu.of) { pc = 0x120018b2; continue; }
  pc = 0x120014b9; continue;
 }
 0x120014b9 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12001548; continue; }
  pc = 0x120014c3; continue;
 }
 0x120014c3 => {
  { let v: u32 = 0xb0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  pc = 0x120014ca; continue;
 }
 0x120014ca => {
  { let v = cpu.rf32(0x88u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x84u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041160u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x12001502; continue; }
  pc = 0x120014f8; continue;
 }
 0x120014f8 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xcu32); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x120014ca; continue; }
  pc = 0x12001500; continue;
 }
 0x12001500 => {
  pc = 0x12001548; continue;
 }
 0x12001502 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v = cpu.rf32(0x84u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.rf32(0x88u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v = cpu.rf32(0x8cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  if (cpu.sf != cpu.of) { pc = 0x1200180f; continue; }
  pc = 0x12001548; continue;
 }
 0x12001548 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  { let v: u32 = cpu.esi; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1200180f; continue; }
  pc = 0x12001579; continue;
 }
 0x12001579 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = 0xacu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  pc = 0x12001588; continue;
 }
 0x12001588 => {
  { let v = cpu.rf32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041158u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x120015bd; continue; }
  pc = 0x120015aa; continue;
 }
 0x120015aa => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xcu32); cpu.edx = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if (cpu.sf != cpu.of) { pc = 0x12001588; continue; }
  pc = 0x120015b4; continue;
 }
 0x120015b4 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  pc = 0x12001815; continue;
 }
 0x120015bd => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1235077cu32); cpu.fcom(a, b);  }
  { let v: u32 = cpu.ebp; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x120015d8; continue; }
  pc = 0x120015d0; continue;
 }
 0x120015d0 => {
  { let v = cpu.st(0); cpu.wf32(0x1235077cu32, v); cpu.fpop(); }
  pc = 0x120015da; continue;
 }
 0x120015d8 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x120015da; continue;
 }
 0x120015da => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebp.wrapping_mul(2)); cpu.ebp = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 2u32); cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x3f8020c5u32; cpu.push(v); }
  { let v: u32 = 0xacu32.wrapping_add(cpu.esp).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x120015fe); f_12001180(cpu);
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x3f8020c5u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001613); f_12001180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xa8u32.wrapping_add(cpu.esp); cpu.esi = v; }
  pc = 0x12001623; continue;
 }
 0x12001623 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x38u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x120017aa; continue; }
  pc = 0x1200162d; continue;
 }
 0x1200162d => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041158u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x120017aa; continue; }
  pc = 0x12001656; continue;
 }
 0x12001656 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x3f8020c5u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1200166b); f_12001180(cpu);
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x3f8020c5u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12001680); f_12001180(cpu);
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xd0u32.wrapping_add(cpu.esp).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xccu32.wrapping_add(cpu.esp).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x120017aa; continue; }
  pc = 0x120016b4; continue;
 }
 0x120016b4 => {
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x120016c0); f_12032030(cpu);
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120016ca); f_12031f70(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x12001719); f_12032030(cpu);
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001723); f_12031f70(cpu);
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0xacu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x48u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x1200176d; continue;
 }
 0x1200176d => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x38u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x120017a2; continue; }
  pc = 0x12001773; continue;
 }
 0x12001773 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x3cu32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x120017a2; continue; }
  pc = 0x12001779; continue;
 }
 0x12001779 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041158u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x120018e2; continue; }
  pc = 0x120017a2; continue;
 }
 0x120017a2 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xcu32); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x1200176d; continue; }
  pc = 0x120017aa; continue;
 }
 0x120017aa => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x12001623; continue; }
  pc = 0x120017be; continue;
 }
 0x120017be => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x12001815; continue;
 }
 0x1200180f => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  pc = 0x12001815; continue;
 }
 0x12001815 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x4u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x120012fa; continue; }
  pc = 0x12001827; continue;
 }
 0x12001827 => {
  { let v: u32 = cpu.r32(0xe8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200185f; continue; }
  pc = 0x12001832; continue;
 }
 0x12001832 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  pc = 0x1200185f; continue;
 }
 0x1200185f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200188b; continue; }
  pc = 0x12001868; continue;
 }
 0x12001868 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1200188b; continue;
 }
 0x1200188b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.add32(cpu.esp, 0xd4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200189d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x2cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xd4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120018b2 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x2cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xd4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120018e2 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xd4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001920); }
 let mut pc: u32 = 0x12001920;
 loop { match pc {
 0x12001920 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x6cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12001965); f_120011e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001c44; continue; }
  pc = 0x12001970; continue;
 }
 0x12001970 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x12041180u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.eax)); cpu.push(0x120019c5); cpu.call(t);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12001a22; continue; }
  pc = 0x120019f8; continue;
 }
 0x120019f8 => {
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041178u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12001c44; continue; }
  pc = 0x12001a0d; continue;
 }
 0x12001a0d => {
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041170u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x12001c44; continue; }
  pc = 0x12001a22; continue;
 }
 0x12001a22 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0x12041180u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.ecx)); cpu.push(0x12001a72); cpu.call(t);
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001aa7; continue; }
  pc = 0x12001a7d; continue;
 }
 0x12001a7d => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001c44; continue; }
  pc = 0x12001a8e; continue;
 }
 0x12001a8e => {
  { let v: u32 = cpu.r32(0x1204bf30u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x120442a4u32; cpu.push(v); }
  cpu.push(0x12001a9f); f_12022680(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001aa7 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x12001b01); f_120011e0(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x12041180u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x18u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.eax)); cpu.push(0x12001b58); cpu.call(t);
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12001bb7; continue; }
  pc = 0x12001b63; continue;
 }
 0x12001b63 => {
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041178u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12001bb7; continue; }
  pc = 0x12001b74; continue;
 }
 0x12001b74 => {
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041168u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12001bb7; continue; }
  pc = 0x12001b85; continue;
 }
 0x12001b85 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001bb7 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041178u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12001c14; continue; }
  pc = 0x12001bf5; continue;
 }
 0x12001bf5 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v = 0x3f8020c5u32; cpu.push(v); }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12001c11); f_12001180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12001c14; continue;
 }
 0x12001c14 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xacu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x12001c44; continue; }
  pc = 0x12001c30; continue;
 }
 0x12001c30 => {
  { let v: u32 = cpu.r32(0x1204bf30u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x12044298u32; cpu.push(v); }
  cpu.push(0x12001c41); f_12022680(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x12001c44; continue;
 }
 0x12001c44 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x6cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001c50); }
 let mut pc: u32 = 0x12001c50;
 loop { match pc {
 0x12001c50 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x12350738u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001c83; continue; }
  pc = 0x12001c7b; continue;
 }
 0x12001c7b => {
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x12001c83; continue;
 }
 0x12001c83 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12001c8d); f_12032070(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b);  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12001cb1; continue; }
  pc = 0x12001c9d; continue;
 }
 0x12001c9d => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001cb1 => {
  { let v: u32 = cpu.r32(0x12350738u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v = cpu.rf32(0x12041108u32); cpu.fpush(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001d0c; continue; }
  pc = 0x12001cc6; continue;
 }
 0x12001cc6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edx)), 0x4u8); }
  if !cpu.zf { pc = 0x12001d0c; continue; }
  pc = 0x12001cce; continue;
 }
 0x12001cce => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041128u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12001ce5; continue; }
  pc = 0x12001cdd; continue;
 }
 0x12001cdd => {
  { let v = cpu.rf32(0x12041128u32); cpu.fpush(v); }
  pc = 0x12001ce7; continue;
 }
 0x12001ce5 => {
  { let v = cpu.st(0); cpu.fpush(v); }
  pc = 0x12001ce7; continue;
 }
 0x12001ce7 => {
  { cpu.and8(cpu.r8(0x1235076cu32), 0x2u8); }
  if cpu.zf { pc = 0x12001cfe; continue; }
  pc = 0x12001cf0; continue;
 }
 0x12001cf0 => {
  { let v = cpu.rf32(0x12350730u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041150u32); cpu.set_st(0, v); }
  pc = 0x12001d0a; continue;
 }
 0x12001cfe => {
  { let v = cpu.rf32(0x12041148u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350730u32); cpu.set_st(0, v); }
  pc = 0x12001d0a; continue;
 }
 0x12001d0a => {
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x12001d0c; continue;
 }
 0x12001d0c => {
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x12001d3d; continue; }
  pc = 0x12001d1a; continue;
 }
 0x12001d1a => {
  { let v = (cpu.r32(0x4u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0xccu32.wrapping_add(cpu.ecx)), 0x10u8); }
  { let v = cpu.st(0) * cpu.rf32(0x1204114cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350730u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  if cpu.zf { pc = 0x12001d3b; continue; }
  pc = 0x12001d35; continue;
 }
 0x12001d35 => {
  { let v = cpu.st(0) * cpu.rf32(0x12041184u32); cpu.set_st(0, v); }
  pc = 0x12001d3b; continue;
 }
 0x12001d3b => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x12001d3d; continue;
 }
 0x12001d3d => {
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12001d56; continue; }
  pc = 0x12001d4e; continue;
 }
 0x12001d4e => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x12041108u32); cpu.fpush(v); }
  pc = 0x12001d56; continue;
 }
 0x12001d56 => {
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001d80); }
 let mut pc: u32 = 0x12001d80;
 loop { match pc {
 0x12001d80 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12001df7; continue; }
  pc = 0x12001db5; continue;
 }
 0x12001db5 => {
  { let v = cpu.rf32(0x12350730u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12001dd4; continue; }
  pc = 0x12001dce; continue;
 }
 0x12001dce => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x12001dd4; continue;
 }
 0x12001dd4 => {
  { let v: u32 = 0x24u32; cpu.eax = v; }
  pc = 0x12001dd9; continue;
 }
 0x12001dd9 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0xffffffdcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x30u32); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  if (cpu.sf != cpu.of) { pc = 0x12001dd9; continue; }
  pc = 0x12001df5; continue;
 }
 0x12001df5 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x12001df7; continue;
 }
 0x12001df7 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001e00); }
 let mut pc: u32 = 0x12001e00;
 loop { match pc {
 0x12001e00 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r8(0xeu32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.edi = v; }
  { let v: u32 = cpu.r8(0xfu32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12001e25; continue; }
  pc = 0x12001e23; continue;
 }
 0x12001e23 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x12001e25; continue;
 }
 0x12001e25 => {
  { let v: u32 = cpu.r8(0x10u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12001e36; continue; }
  pc = 0x12001e34; continue;
 }
 0x12001e34 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x12001e36; continue;
 }
 0x12001e36 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x12001e44; continue; }
  pc = 0x12001e3a; continue;
 }
 0x12001e3a => {
  { let v = cpu.rf32(0x12041108u32); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001e44 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.rf64(0x12041188u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12001e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12001e90); }
 let mut pc: u32 = 0x12001e90;
 loop { match pc {
 0x12001e90 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x12001ea7; continue; }
  pc = 0x12001ea1; continue;
 }
 0x12001ea1 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001ea7 => {
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x12001eb8; continue; }
  pc = 0x12001eb2; continue;
 }
 0x12001eb2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001eb8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0xccu32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if !cpu.zf { pc = 0x12001ed0; continue; }
  pc = 0x12001ec5; continue;
 }
 0x12001ec5 => {
  { cpu.sub32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x12001ed0; continue; }
  pc = 0x12001eca; continue;
 }
 0x12001eca => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001ed0 => {
  { let v = cpu.rf32(0x12350704u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041198u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12350708u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041198u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1235070cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041198u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x10u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xd8u32.wrapping_add(cpu.eax)); cpu.push(0x12001f3c); cpu.call(t);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.r32(0x18u32.wrapping_add(cpu.ecx)), cpu.eax); }
  if !cpu.zf { pc = 0x12001f50; continue; }
  pc = 0x12001f4a; continue;
 }
 0x12001f4a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001f50 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x12041194u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xd8u32.wrapping_add(cpu.ecx)); cpu.push(0x12001f72); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12001f7f; continue; }
  pc = 0x12001f79; continue;
 }
 0x12001f79 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12001f7f => {
  { let v = cpu.rf32(0x12350704u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x12041190u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12350708u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x12041190u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1235070cu32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x12041190u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x44160000u32; cpu.w32(0x2cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x8u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = 0x7d0u32; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002000); }
 let mut pc: u32 = 0x12002000;
 loop { match pc {
 0x12002000 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 13u32); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12002018); f_12001920(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = (cpu.r32(0x30u32.wrapping_add(cpu.eax)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350730u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.eax)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12002063; continue; }
  pc = 0x12002049; continue;
 }
 0x12002049 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xfffff7e1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x12002063; continue;
 }
 0x12002063 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002070); }
 let mut pc: u32 = 0x12002070;
 loop { match pc {
 0x12002070 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  cpu.push(0x12002078); f_12001e90(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12002085; continue; }
  pc = 0x1200207c; continue;
 }
 0x1200207c => {
  cpu.push(0x12002081); f_12002000(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002085 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { cpu.and8(cpu.r8(0xccu32.wrapping_add(cpu.eax)), 0x10u8); }
  if cpu.zf { pc = 0x120020ac; continue; }
  pc = 0x12002093; continue;
 }
 0x12002093 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x120411a0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x120020ac; continue; }
  pc = 0x120020a5; continue;
 }
 0x120020a5 => {
  { let v: u32 = 0xc1200000u32; cpu.w32(0x2cu32.wrapping_add(cpu.ecx), v); }
  pc = 0x120020ac; continue;
 }
 0x120020ac => {
  cpu.push(0x120020b1); f_12001c50(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120020bf); f_12001e00(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x12002101; continue; }
  pc = 0x120020cf; continue;
 }
 0x120020cf => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u8 = cpu.r8(0xccu32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x120020f9; continue; }
  pc = 0x120020f1; continue;
 }
 0x120020f1 => {
  { let v = cpu.rf32(0x120411a0u32); cpu.fpush(v); }
  pc = 0x12002157; continue;
 }
 0x120020f9 => {
  { let v = cpu.rf32(0x1204119cu32); cpu.fpush(v); }
  pc = 0x12002157; continue;
 }
 0x12002101 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x12u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r8(0x13u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  pc = 0x12002121; continue;
 }
 0x12002121 => {
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350704u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xcu32); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x1235070cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); cpu.fpop(); }
  if (cpu.sf != cpu.of) { pc = 0x12002121; continue; }
  pc = 0x12002143; continue;
 }
 0x12002143 => {
  { let v: u32 = cpu.r8(0x14u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x12002157; continue;
 }
 0x12002157 => {
  { cpu.and8(cpu.r8(0xccu32.wrapping_add(cpu.ecx)), 0x10u8); }
  if cpu.zf { pc = 0x1200217e; continue; }
  pc = 0x12002160; continue;
 }
 0x12002160 => {
  { cpu.sub32(cpu.r32(0xd0u32.wrapping_add(cpu.ecx)), 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1200217e; continue; }
  pc = 0x12002169; continue;
 }
 0x12002169 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1200217e; continue; }
  pc = 0x12002176; continue;
 }
 0x12002176 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x12041108u32); cpu.fpush(v); }
  pc = 0x1200217e; continue;
 }
 0x1200217e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1200219c); f_12031f70(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = (cpu.r32(0x34u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041130u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x120021c6; continue; }
  pc = 0x120021c0; continue;
 }
 0x120021c0 => {
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x120021c8; continue;
 }
 0x120021c6 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x120021c8; continue;
 }
 0x120021c8 => {
  { let v: u32 = cpu.r32(0x12041140u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x120021de); f_12001d80(cpu);
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x120021e5); f_120011e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120021f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120021f0); }
 let mut pc: u32 = 0x120021f0;
 loop { match pc {
 0x120021f0 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 13u32); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12002208); f_12001920(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = (cpu.r32(0x30u32.wrapping_add(cpu.eax)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350730u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.eax)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x120411a4u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12002253; continue; }
  pc = 0x12002239; continue;
 }
 0x12002239 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xfffff7e1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x12002253; continue;
 }
 0x12002253 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002260); }
 let mut pc: u32 = 0x12002260;
 loop { match pc {
 0x12002260 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x12002277; continue; }
  pc = 0x12002271; continue;
 }
 0x12002271 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002277 => {
  { cpu.sub32(cpu.r32(0xd0u32.wrapping_add(cpu.eax)), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12002286; continue; }
  pc = 0x12002280; continue;
 }
 0x12002280 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002286 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x12350780u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x12350784u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x12350788u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120022bb); f_12032070(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x120022d1; continue; }
  pc = 0x120022cb; continue;
 }
 0x120022cb => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120022d1 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x24u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x120022e2); f_12032070(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x120411b0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x120022f8; continue; }
  pc = 0x120022f2; continue;
 }
 0x120022f2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120022f8 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = 0x42480000u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x120411acu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12002329; continue; }
  pc = 0x12002324; continue;
 }
 0x12002324 => {
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002340; continue;
 }
 0x12002329 => {
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x120411a8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12002340; continue; }
  pc = 0x12002339; continue;
 }
 0x12002339 => {
  { let v: u32 = 0xc2480000u32; cpu.w32(0x24u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002340; continue;
 }
 0x12002340 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x120411acu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1200236c; continue; }
  pc = 0x12002367; continue;
 }
 0x12002367 => {
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002383; continue;
 }
 0x1200236c => {
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x120411a8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12002383; continue; }
  pc = 0x1200237c; continue;
 }
 0x1200237c => {
  { let v: u32 = 0xc2480000u32; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002383; continue;
 }
 0x12002383 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x43fa0000u32; cpu.w32(0x2cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x8u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x7d0u32; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120023c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120023c0); }
 let mut pc: u32 = 0x120023c0;
 loop { match pc {
 0x120023c0 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12002407; continue; }
  pc = 0x120023da; continue;
 }
 0x120023da => {
  { let v = cpu.rf32(0x12350794u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x120411b4u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x12002407; continue; }
  pc = 0x120023ef; continue;
 }
 0x120023ef => {
  { let a = cpu.st(0); let b = cpu.rf32(0x120411b4u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12002409; continue; }
  pc = 0x120023fc; continue;
 }
 0x120023fc => {
  { let v: u32 = 0x5u32; cpu.w32(0xb0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002407 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x12002409; continue;
 }
 0x12002409 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002410); }
 let mut pc: u32 = 0x12002410;
 loop { match pc {
 0x12002410 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x38u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.r8(0x12u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x13u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12002461); f_12001e00(cpu);
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x12350704u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x12350710u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x12350708u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x12350714u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x120024b3); f_12031f70(cpu);
  { let v: u32 = cpu.r32(0x1204113cu32); cpu.edx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x120024d1); f_12001d80(cpu);
  { let v: u32 = cpu.r32(0x1235073cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x120024fe; continue; }
  pc = 0x120024df; continue;
 }
 0x120024df => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v = 0x3f8020c5u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x12350758u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120024fb); f_12001180(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x120024fe; continue;
 }
 0x120024fe => {
  { let v: u32 = cpu.r32(0x12350738u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12002579; continue; }
  pc = 0x12002507; continue;
 }
 0x12002507 => {
  { let v: u32 = cpu.r32(0x1235073cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12002579; continue; }
  pc = 0x12002510; continue;
 }
 0x12002510 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = (cpu.r32(0x30u32.wrapping_add(cpu.eax)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x12350730u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.push(0x1200254a); f_120011e0(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002594; continue;
 }
 0x12002579 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 13u32); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12002591); f_120011e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12002594; continue;
 }
 0x12002594 => {
  cpu.push(0x12002599); f_12002260(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120025a2; continue; }
  pc = 0x1200259d; continue;
 }
 0x1200259d => {
  cpu.push(0x120025a2); f_120021f0(cpu);
  pc = 0x120025a2; continue;
 }
 0x120025a2 => {
  cpu.push(0x120025a7); f_120023c0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x38u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120025b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120025b0); }
 let mut pc: u32 = 0x120025b0;
 loop { match pc {
 0x120025b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x9cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.rf32(0xa4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x0u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x120025f0); f_120326c0(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x12044280u32; cpu.push(v); }
  cpu.push(0x12002604); f_12032120(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1204428cu32; cpu.push(v); }
  cpu.push(0x12002618); f_12032120(cpu);
  { let v: u32 = cpu.r32(0xc8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x48u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x50u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x120411bcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x58u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x12044274u32; cpu.push(v); }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x12044268u32; cpu.push(v); }
  { let v: u32 = 0xa0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.eax)); cpu.push(0x120026c1); cpu.call(t);
  { let v = cpu.rf32(0xb0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x48u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x120026e1; continue; }
  pc = 0x120026d8; continue;
 }
 0x120026d8 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x9cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120026e1 => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x120411bcu32); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x12044274u32; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x12044268u32; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.eax)); cpu.push(0x12002742); cpu.call(t);
  { let v = cpu.rf32(0x88u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x12002762; continue; }
  pc = 0x12002759; continue;
 }
 0x12002759 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x9cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002762 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x9cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002770); }
 let mut pc: u32 = 0x12002770;
 loop { match pc {
 0x12002770 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x80u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.rf32(0xc0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xb4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x10u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x1204116cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x120411bcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.rf32(0xa4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x120027ee; continue;
 }
 0x120027ee => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12002801); f_120326c0(cpu);
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x58u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x60u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.eax)); cpu.push(0x12002860); cpu.call(t);
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xa4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x98u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.eax)); cpu.push(0x120028bb); cpu.call(t);
  { let v = cpu.rf32(0xa8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x50u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x1200295a; continue; }
  pc = 0x120028d6; continue;
 }
 0x120028d6 => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x68u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.eax)); cpu.push(0x12002925); cpu.call(t);
  { let v = cpu.rf32(0x78u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1200295a; continue; }
  pc = 0x12002939; continue;
 }
 0x12002939 => {
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  pc = 0x1200295a; continue;
 }
 0x1200295a => {
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x120411c0u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x120027ee; continue; }
  pc = 0x12002972; continue;
 }
 0x12002972 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1200299b; continue; }
  pc = 0x12002976; continue;
 }
 0x12002976 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1200297c); f_12031f70(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1200299b; continue; }
  pc = 0x1200298c; continue;
 }
 0x1200298c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200299b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120029b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120029b0); }
 let mut pc: u32 = 0x120029b0;
 loop { match pc {
 0x120029b0 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x120029cf; continue; }
  pc = 0x120029c5; continue;
 }
 0x120029c5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120029cf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x48u32.wrapping_add(cpu.ecx)), cpu.esi); }
  if cpu.zf { pc = 0x12002b54; continue; }
  pc = 0x120029da; continue;
 }
 0x120029da => {
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x120411c8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x120411c8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x120411c8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x120411c4u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x18u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12002a28); f_120025b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12002b4a; continue; }
  pc = 0x12002a33; continue;
 }
 0x12002a33 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12002a3d); f_120025b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12002b4a; continue; }
  pc = 0x12002a48; continue;
 }
 0x12002a48 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12002a5f; continue; }
  pc = 0x12002a56; continue;
 }
 0x12002a56 => {
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x50u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  pc = 0x12002a5f; continue;
 }
 0x12002a5f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x50u32.wrapping_add(cpu.ecx)), cpu.esi); }
  if !cpu.zf { pc = 0x12002a91; continue; }
  pc = 0x12002a66; continue;
 }
 0x12002a66 => {
  { let v: u32 = 0x54u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x18u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12002a73); f_12002770(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12002b54; continue; }
  pc = 0x12002a7e; continue;
 }
 0x12002a7e => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x50u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  pc = 0x12002a91; continue;
 }
 0x12002a91 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x18u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.eax)); cpu.push(0x12002aec); cpu.call(t);
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x12002b10; continue; }
  pc = 0x12002b00; continue;
 }
 0x12002b00 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002b10 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002b4a => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x50u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002b54; continue;
 }
 0x12002b54 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002b60); }
 let mut pc: u32 = 0x12002b60;
 loop { match pc {
 0x12002b60 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x38u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xd0u32.wrapping_add(cpu.eax)), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12002baf; continue; }
  pc = 0x12002b71; continue;
 }
 0x12002b71 => {
  { let v = cpu.rf32(0x12350760u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x123506e8u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1235075cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x123506e4u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x12350758u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x123506e0u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12002baf; continue; }
  pc = 0x12002ba6; continue;
 }
 0x12002ba6 => {
  cpu.push(0x12002bab); f_12002070(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x38u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002baf => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12002bb6); f_12001c50(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.r8(0x12u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x13u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { cpu.movs(4, true); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12002bf3); f_12001e00(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { cpu.and8(cpu.r8(0x9u32.wrapping_add(cpu.ecx)), 0x8u8); }
  if cpu.zf { pc = 0x12002c35; continue; }
  pc = 0x12002c06; continue;
 }
 0x12002c06 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12002c35; continue; }
  pc = 0x12002c17; continue;
 }
 0x12002c17 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x12002c35; continue; }
  pc = 0x12002c28; continue;
 }
 0x12002c28 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12350734u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12002c3e; continue;
 }
 0x12002c35 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  pc = 0x12002c3e; continue;
 }
 0x12002c3e => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xc8u32.wrapping_add(cpu.eax)), 0x5au32); }
  if (cpu.sf != cpu.of) { pc = 0x12002c66; continue; }
  pc = 0x12002c4f; continue;
 }
 0x12002c4f => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x4b0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12002c66; continue; }
  pc = 0x12002c58; continue;
 }
 0x12002c58 => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x120411d8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x12002c66; continue;
 }
 0x12002c66 => {
  { let v = 0x3f8020c5u32; cpu.push(v); }
  { let v = 0x12350704u32; cpu.push(v); }
  { let v = 0x12350758u32; cpu.push(v); }
  { let v = 0x12350704u32; cpu.push(v); }
  cpu.push(0x12002c7f); f_12001180(cpu);
  { let v = 0x3f8020c5u32; cpu.push(v); }
  { let v = 0x12350710u32; cpu.push(v); }
  { let v = 0x12350758u32; cpu.push(v); }
  { let v = 0x12350710u32; cpu.push(v); }
  cpu.push(0x12002c98); f_12001180(cpu);
  { let v = 0x12350704u32; cpu.push(v); }
  cpu.push(0x12002ca2); f_12031f70(cpu);
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = 0x12350710u32; cpu.push(v); }
  cpu.push(0x12002cae); f_12031f70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x12002cb5; continue;
 }
 0x12002cb5 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350704u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350710u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xcu32); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); cpu.fpop(); }
  if (cpu.sf != cpu.of) { pc = 0x12002cb5; continue; }
  pc = 0x12002cd7; continue;
 }
 0x12002cd7 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12002cf9); f_12031f70(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if cpu.zf { pc = 0x12002d32; continue; }
  pc = 0x12002d14; continue;
 }
 0x12002d14 => {
  { let v = (cpu.r32(0x34u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1204112cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12002d30; continue; }
  pc = 0x12002d2a; continue;
 }
 0x12002d2a => {
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x12002d32; continue;
 }
 0x12002d30 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x12002d32; continue;
 }
 0x12002d32 => {
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x12002d78; continue; }
  pc = 0x12002d42; continue;
 }
 0x12002d42 => {
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x120411d0u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x12041130u32); cpu.fpush(v); }
  { let v = cpu.rf64(0x12041178u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf64(0x12041178u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0) * (cpu.r32(0x34u32.wrapping_add(cpu.ecx)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12002d76; continue; }
  pc = 0x12002d70; continue;
 }
 0x12002d70 => {
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x12002d78; continue;
 }
 0x12002d76 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x12002d78; continue;
 }
 0x12002d78 => {
  { cpu.and8(cpu.r8(0x1235076cu32), 0x2u8); }
  if !cpu.zf { pc = 0x12002d91; continue; }
  pc = 0x12002d81; continue;
 }
 0x12002d81 => {
  { cpu.and8((cpu.edx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x12002d91; continue; }
  pc = 0x12002d86; continue;
 }
 0x12002d86 => {
  { let v: u32 = cpu.r32(0x12041138u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x12002d9b; continue;
 }
 0x12002d91 => {
  { let v: u32 = cpu.r32(0x1204113cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x12002d9b; continue;
 }
 0x12002d9b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12002daf); f_12001d80(cpu);
  { let v: u8 = cpu.r8(0x1235076cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x12002dc8; continue; }
  pc = 0x12002dc0; continue;
 }
 0x12002dc0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x12002dde; continue; }
  pc = 0x12002dc8; continue;
 }
 0x12002dc8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = (cpu.r32(0x30u32.wrapping_add(cpu.eax)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350730u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.eax)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  pc = 0x12002dde; continue;
 }
 0x12002dde => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x12002e00; continue; }
  pc = 0x12002df0; continue;
 }
 0x12002df0 => {
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12002e14; continue; }
  pc = 0x12002e00; continue;
 }
 0x12002e00 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 13u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12002e11); f_12001920(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12002e14; continue;
 }
 0x12002e14 => {
  cpu.push(0x12002e19); f_120029b0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x38u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002e20); }
 let mut pc: u32 = 0x12002e20;
 loop { match pc {
 0x12002e20 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x12350738u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12002ec9; continue; }
  pc = 0x12002e2e; continue;
 }
 0x12002e2e => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12002e3e); f_12032070(cpu);
  { let v = cpu.st(0) - cpu.rf32(0x120411dcu32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  if cpu.zf { pc = 0x12002e86; continue; }
  pc = 0x12002e60; continue;
 }
 0x12002e60 => {
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12002e86 => {
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12002e8f); f_12031f70(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x12002ec9; continue;
 }
 0x12002ec9 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12002ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12002ed0); }
 let mut pc: u32 = 0x12002ed0;
 loop { match pc {
 0x12002ed0 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x5au32; cpu.w32(0xacu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12002ef5); f_12032070(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b);  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12002f39; continue; }
  pc = 0x12002f05; continue;
 }
 0x12002f05 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12196264u32); cpu.eax = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12196268u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1219626cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.edx), v); }
  pc = 0x12002fb4; continue;
 }
 0x12002f39 => {
  { let v = cpu.rf32(0x12041148u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x120411e0u32); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041128u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12002f5c; continue; }
  pc = 0x12002f54; continue;
 }
 0x12002f54 => {
  { let v = cpu.rf32(0x12041128u32); cpu.fpush(v); }
  pc = 0x12002f5e; continue;
 }
 0x12002f5c => {
  { let v = cpu.st(1); cpu.fpush(v); }
  pc = 0x12002f5e; continue;
 }
 0x12002f5e => {
  { let v = cpu.rf32(0x12350730u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2) * cpu.st(0); cpu.set_st(2, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(2) - cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12002f85; continue; }
  pc = 0x12002f7d; continue;
 }
 0x12002f7d => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x12041108u32); cpu.fpush(v); }
  pc = 0x12002f85; continue;
 }
 0x12002f85 => {
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x12002fb4; continue;
 }
 0x12002fb4 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12002fc3); f_12001e00(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.r8(0x12u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r8(0x13u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  pc = 0x12002ff0; continue;
 }
 0x12002ff0 => {
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350704u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12350710u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xcu32); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)), v); cpu.fpop(); }
  if (cpu.sf != cpu.of) { pc = 0x12002ff0; continue; }
  pc = 0x1200300e; continue;
 }
 0x1200300e => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r8(0x14u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12003045); f_12031f70(cpu);
  { let v: u32 = cpu.r32(0x12041138u32); cpu.edx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12003063); f_12001d80(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v = cpu.rf32(0x12350730u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.rf32(0x12350730u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v = cpu.rf32(0x12350730u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120030b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120030b0); }
 let mut pc: u32 = 0x120030b0;
 loop { match pc {
 0x120030b0 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x120030d0; continue; }
  pc = 0x120030bc; continue;
 }
 0x120030bc => {
  { let v: u32 = cpu.r32(0x1204bf30u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x120442bcu32; cpu.push(v); }
  cpu.push(0x120030cd); f_12022680(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x120030d0; continue;
 }
 0x120030d0 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x3ffu32; cpu.w32(0x44u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1235073cu32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x12350738u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003100); }
 let mut pc: u32 = 0x12003100;
 loop { match pc {
 0x12003100 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x54u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf64(0x120411f0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x18u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.eax)); cpu.push(0x1200315c); cpu.call(t);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = 0x12350740u32; cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x60u32); cpu.edi = v; }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x12003199; continue; }
  pc = 0x1200318f; continue;
 }
 0x1200318f => {
  cpu.push(0x12003194); f_120030b0(cpu);
  pc = 0x1200341d; continue;
 }
 0x12003199 => {
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041178u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x120031e9; continue; }
  pc = 0x120031aa; continue;
 }
 0x120031aa => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = 0x3ffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.ecx)), cpu.edi); }
  if cpu.zf { pc = 0x120031d9; continue; }
  pc = 0x120031bb; continue;
 }
 0x120031bb => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x120031d9; continue; }
  pc = 0x120031c0; continue;
 }
 0x120031c0 => {
  { let v: u32 = cpu.r32(0x1204bf30u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x120442f0u32; cpu.push(v); }
  cpu.push(0x120031d1); f_12022680(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x120031d9; continue;
 }
 0x120031d9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1235073cu32, v); }
  pc = 0x120032d4; continue;
 }
 0x120031e9 => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041168u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x120032ea; continue; }
  pc = 0x120031fe; continue;
 }
 0x120031fe => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1200321c; continue; }
  pc = 0x12003208; continue;
 }
 0x12003208 => {
  { let v: u32 = cpu.r32(0x1204bf30u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x120442e4u32; cpu.push(v); }
  cpu.push(0x12003219); f_12022680(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1200321c; continue;
 }
 0x1200321c => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.rf32(0x120411ecu32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v = cpu.st(0) / cpu.rf32(0x12350730u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  cpu.push(0x12003264); f_120011e0(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12003274); f_12032070(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x120411b8u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0) / cpu.rf32(0x12350730u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x120032ea; continue; }
  pc = 0x120032bb; continue;
 }
 0x120032bb => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x3ffu32; cpu.w32(0x44u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x1235073cu32, v); }
  pc = 0x120032d4; continue;
 }
 0x120032d4 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x12350738u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.edx), v); }
  pc = 0x1200342d; continue;
 }
 0x120032ea => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1200337c; continue; }
  pc = 0x12003302; continue;
 }
 0x12003302 => {
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x120411e8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1200337c; continue; }
  pc = 0x12003328; continue;
 }
 0x12003328 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ecx)), cpu.esi); }
  if cpu.zf { pc = 0x12003346; continue; }
  pc = 0x1200332d; continue;
 }
 0x1200332d => {
  { let v: u32 = cpu.r32(0x1204bf30u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x120442d8u32; cpu.push(v); }
  cpu.push(0x1200333d); f_12022680(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x12003346; continue;
 }
 0x12003346 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x3ffu32; cpu.w32(0x44u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1235073cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x12350738u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1235073cu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x54u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200337c => {
  { let v: u32 = 0x1u32; cpu.w32(0x1235073cu32, v); }
  { let v: u32 = 0x1u32; cpu.w32(0x12350738u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x120033af; continue; }
  pc = 0x12003399; continue;
 }
 0x12003399 => {
  { let v: u8 = (cpu.eax as u8) & 0xf7u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  pc = 0x120033af; continue;
 }
 0x120033af => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x8u8); }
  if cpu.zf { pc = 0x120033cf; continue; }
  pc = 0x120033b9; continue;
 }
 0x120033b9 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) & 0xf7u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  pc = 0x120033cf; continue;
 }
 0x120033cf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x44u32.wrapping_add(cpu.edx)), 0x3ffu32); }
  if !cpu.zf { pc = 0x120033fd; continue; }
  pc = 0x120033da; continue;
 }
 0x120033da => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ecx)), cpu.esi); }
  if cpu.zf { pc = 0x120033f2; continue; }
  pc = 0x120033df; continue;
 }
 0x120033df => {
  { let v: u32 = cpu.r32(0x1204bf30u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x120442ccu32; cpu.push(v); }
  cpu.push(0x120033ef); f_12022680(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x120033f2; continue;
 }
 0x120033f2 => {
  cpu.push(0x120033f7); f_12003640(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  pc = 0x120033fd; continue;
 }
 0x120033fd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x2cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1200341a); f_12001140(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1200341d; continue;
 }
 0x1200341d => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x12350738u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1200342d; continue;
 }
 0x1200342d => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1235073cu32); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x54u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003450); }
 let mut pc: u32 = 0x12003450;
 loop { match pc {
 0x12003450 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0xd0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xccu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1204116cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xd8u32.wrapping_add(cpu.eax)); cpu.push(0x120034b7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x38u8); }
  if cpu.zf { pc = 0x12003558; continue; }
  pc = 0x120034c2; continue;
 }
 0x120034c2 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xccu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xd0u32.wrapping_add(cpu.edx), v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xd8u32.wrapping_add(cpu.eax)); cpu.push(0x1200350d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x38u8); }
  if cpu.zf { pc = 0x12003558; continue; }
  pc = 0x12003514; continue;
 }
 0x12003514 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = (cpu.r32(0x8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x2u32; cpu.w32(0xd0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xd8u32.wrapping_add(cpu.eax)); cpu.push(0x12003542); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x38u8); }
  if cpu.zf { pc = 0x12003558; continue; }
  pc = 0x12003549; continue;
 }
 0x12003549 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.w32(0xd0u32.wrapping_add(cpu.eax), v); }
  pc = 0x12003558; continue;
 }
 0x12003558 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003560); }
 let mut pc: u32 = 0x12003560;
 loop { match pc {
 0x12003560 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = 0xc1700000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = 0x41700000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xbcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x2u32); }
  if !cpu.zf { pc = 0x120035d4; continue; }
  pc = 0x120035b7; continue;
 }
 0x120035b7 => {
  { let v: u32 = 0x42000000u32; cpu.w32(0xc8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x5au32; cpu.w32(0xacu32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120035d4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x120035f7; continue; }
  pc = 0x120035db; continue;
 }
 0x120035db => {
  { let v: u32 = 0x42440000u32; cpu.w32(0xc8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x2du32; cpu.w32(0xacu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120035f7 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x4u8); }
  { let v: u32 = 0x42c00000u32; cpu.w32(0xc8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  if cpu.zf { pc = 0x12003628; continue; }
  pc = 0x1200360c; continue;
 }
 0x1200360c => {
  { let v: u32 = 0x42440000u32; cpu.w32(0xbcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x5au32; cpu.w32(0xacu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003628 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x5au32; cpu.w32(0xacu32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003640); }
 let mut pc: u32 = 0x12003640;
 loop { match pc {
 0x12003640 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v = cpu.rf32(0x12350794u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x12350788u32); cpu.set_st(0, v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041218u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x12003752; continue; }
  pc = 0x1200368e; continue;
 }
 0x1200368e => {
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2) + cpu.st(0); cpu.set_st(2, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x12041210u32); cpu.set_st(0, v); }
  if cpu.zf { pc = 0x12003758; continue; }
  pc = 0x120036bd; continue;
 }
 0x120036bd => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x120036c8; continue; }
  pc = 0x120036c2; continue;
 }
 0x120036c2 => {
  { let v = cpu.st(0) * cpu.rf32(0x12041208u32); cpu.set_st(0, v); }
  pc = 0x120036c8; continue;
 }
 0x120036c8 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x120036d7; continue; }
  pc = 0x120036d1; continue;
 }
 0x120036d1 => {
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  pc = 0x120036d7; continue;
 }
 0x120036d7 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x12003758; continue; }
  pc = 0x120036e4; continue;
 }
 0x120036e4 => {
  { cpu.and8(cpu.r8(0x1235076cu32), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x12003758; continue; }
  pc = 0x120036ec; continue;
 }
 0x120036ec => {
  { let a = cpu.st(0); let b = cpu.rf32(0x12041204u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12003707; continue; }
  pc = 0x120036f9; continue;
 }
 0x120036f9 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x4u32; cpu.w32(0xb0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003707 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x12041200u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12003722; continue; }
  pc = 0x12003714; continue;
 }
 0x12003714 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x3u32; cpu.w32(0xb0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003722 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x120411fcu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1200373d; continue; }
  pc = 0x1200372f; continue;
 }
 0x1200372f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x2u32; cpu.w32(0xb0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200373d => {
  { let a = cpu.st(0); let b = cpu.rf32(0x120411f8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1200375a; continue; }
  pc = 0x1200374a; continue;
 }
 0x1200374a => {
  { let v: u32 = cpu.edx; cpu.w32(0xb0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003752 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x12003758; continue;
 }
 0x12003758 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x1200375a; continue;
 }
 0x1200375a => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003760); }
 let mut pc: u32 = 0x12003760;
 loop { match pc {
 0x12003760 => {
  { let v: u32 = cpu.r32(0x12350798u32); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12003790; continue; }
  pc = 0x1200376e; continue;
 }
 0x1200376e => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x120037b6; continue; }
  pc = 0x1200377d; continue;
 }
 0x1200377d => {
  { let v: u32 = 0x6u32; cpu.w32(0xb0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x12350798u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120037a9; continue; }
  pc = 0x12003790; continue;
 }
 0x12003790 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x120037ae; continue; }
  pc = 0x1200379f; continue;
 }
 0x1200379f => {
  { let v: u32 = 0x7u32; cpu.w32(0xb0u32.wrapping_add(cpu.eax), v); }
  pc = 0x120037a9; continue;
 }
 0x120037a9 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  pc = 0x120037ae; continue;
 }
 0x120037ae => {
  { cpu.sub32(cpu.r32(0x12350798u32), cpu.ecx); }
  if cpu.zf { pc = 0x120037d5; continue; }
  pc = 0x120037b6; continue;
 }
 0x120037b6 => {
  { cpu.sub32(cpu.r32(0xd0u32.wrapping_add(cpu.eax)), cpu.ecx); }
  if !cpu.zf { pc = 0x120037cd; continue; }
  pc = 0x120037be; continue;
 }
 0x120037be => {
  { let v: u32 = 0x8u32; cpu.w32(0xb0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  pc = 0x120037cd; continue;
 }
 0x120037cd => {
  { cpu.sub32(cpu.r32(0x12350798u32), cpu.ecx); }
  if !cpu.zf { pc = 0x120037e7; continue; }
  pc = 0x120037d5; continue;
 }
 0x120037d5 => {
  { cpu.sub32(cpu.r32(0xd0u32.wrapping_add(cpu.eax)), cpu.ecx); }
  if cpu.zf { pc = 0x120037e7; continue; }
  pc = 0x120037dd; continue;
 }
 0x120037dd => {
  { let v: u32 = 0x9u32; cpu.w32(0xb0u32.wrapping_add(cpu.eax), v); }
  pc = 0x120037e7; continue;
 }
 0x120037e7 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120037f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120037f0); }
 let mut pc: u32 = 0x120037f0;
 loop { match pc {
 0x120037f0 => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003828; continue; }
  pc = 0x120037fe; continue;
 }
 0x120037fe => {
  { let v: u32 = cpu.r32(0x12350734u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x12003823; continue; }
  pc = 0x12003808; continue;
 }
 0x12003808 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xfffff7e1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003823 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12003828; continue;
 }
 0x12003828 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003830); }
 let mut pc: u32 = 0x12003830;
 loop { match pc {
 0x12003830 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edx)), 0x40u8); }
  if !cpu.zf { pc = 0x120038ae; continue; }
  pc = 0x1200383a; continue;
 }
 0x1200383a => {
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120038ae; continue; }
  pc = 0x12003844; continue;
 }
 0x12003844 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x1200384c; continue;
 }
 0x1200384c => {
  { let v: u16 = cpu.r16(0x38u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16).wrapping_add(cpu.r16(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(2)))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1200388e; continue; }
  pc = 0x1200385a; continue;
 }
 0x1200385a => {
  { cpu.sub16((cpu.eax as u16), 0x3e80u16); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12003875; continue; }
  pc = 0x12003860; continue;
 }
 0x12003860 => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0x3e80u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0x3e80u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x38u32.wrapping_add(cpu.edx), v); }
  pc = 0x1200388e; continue;
 }
 0x12003875 => {
  { cpu.sub16((cpu.eax as u16), 0xc180u16); }
  if (cpu.sf == cpu.of) { pc = 0x1200388e; continue; }
  pc = 0x1200387b; continue;
 }
 0x1200387b => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0xffffc180u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0xffffc180u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x38u32.wrapping_add(cpu.edx), v); }
  pc = 0x1200388e; continue;
 }
 0x1200388e => {
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  { let v = cpu.st(0) * cpu.rf64(0x12041220u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x9cu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)), v); cpu.fpop(); }
  if (cpu.sf != cpu.of) { pc = 0x1200384c; continue; }
  pc = 0x120038ac; continue;
 }
 0x120038ac => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x120038ae; continue;
 }
 0x120038ae => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120038b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120038b0); }
 let mut pc: u32 = 0x120038b0;
 loop { match pc {
 0x120038b0 => {
  { let v: u32 = cpu.r32(0x1204bf30u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x54u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1235079cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1204bf30u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xccu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xd0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xb0u32.wrapping_add(cpu.eax)), cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1200390b; continue; }
  pc = 0x120038fa; continue;
 }
 0x120038fa => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xfdffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  pc = 0x1200390b; continue;
 }
 0x1200390b => {
  { cpu.and8(cpu.r8(0x9u32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x12003923; continue; }
  pc = 0x12003911; continue;
 }
 0x12003911 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x9u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x12u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x13u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  pc = 0x12003923; continue;
 }
 0x12003923 => {
  { let v: u32 = 0x2fu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x123506e0u32; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.eax; cpu.w32(0x12350734u32, v); }
  if (cpu.sf == cpu.of) { pc = 0x1200394e; continue; }
  pc = 0x12003946; continue;
 }
 0x12003946 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x12350734u32, v); }
  pc = 0x1200395f; continue;
 }
 0x1200394e => {
  { cpu.sub32(cpu.eax, 0xc8u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1200395f; continue; }
  pc = 0x12003955; continue;
 }
 0x12003955 => {
  { let v: u32 = 0xc8u32; cpu.w32(0x12350734u32, v); }
  pc = 0x1200395f; continue;
 }
 0x1200395f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = (cpu.r32(0x12350734u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x12350780u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x12041228u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x12350784u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x12350788u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1235078cu32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x12350790u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x12350730u32, v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x12350794u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x120039cb); f_12003830(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v = 0x123506f8u32; cpu.push(v); }
  { let v = 0x123506ecu32; cpu.push(v); }
  { let v = 0x123506e0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xa0u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x120039ed); f_120326c0(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = 0x1235071cu32; cpu.push(v); }
  { let v = 0x12350710u32; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = 0x12350704u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12003a30); f_120326c0(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = 0x2u32; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x12003a5d; continue; }
  pc = 0x12003a44; continue;
 }
 0x12003a44 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x12u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x13u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  pc = 0x12003a5d; continue;
 }
 0x12003a5d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.ebp); }
  if !cpu.zf { pc = 0x12003a76; continue; }
  pc = 0x12003a64; continue;
 }
 0x12003a64 => {
  cpu.push(0x12003a69); f_12002ed0(cpu);
  cpu.push(0x12003a6e); f_120037f0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x54u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003a76 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12003c57; continue; }
  pc = 0x12003a81; continue;
 }
 0x12003a81 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x2u8); }
  if !cpu.zf { pc = 0x12003c57; continue; }
  pc = 0x12003a8a; continue;
 }
 0x12003a8a => {
  cpu.push(0x12003a8f); f_12003450(cpu);
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12350798u32, v); }
  cpu.push(0x12003aa0); f_12003560(cpu);
  cpu.push(0x12003aa5); f_12003100(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.edi); }
  if !cpu.zf { pc = 0x12003ab7; continue; }
  pc = 0x12003ab2; continue;
 }
 0x12003ab2 => {
  cpu.push(0x12003ab7); f_12002e20(cpu);
  pc = 0x12003ab7; continue;
 }
 0x12003ab7 => {
  cpu.push(0x12003abc); f_120037f0(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x12003ad2; continue; }
  pc = 0x12003acb; continue;
 }
 0x12003acb => {
  cpu.push(0x12003ad0); f_12002000(cpu);
  pc = 0x12003b01; continue;
 }
 0x12003ad2 => {
  { cpu.sub32(cpu.r32(0x12350738u32), cpu.ebx); }
  if cpu.zf { pc = 0x12003ae1; continue; }
  pc = 0x12003ada; continue;
 }
 0x12003ada => {
  cpu.push(0x12003adf); f_12002b60(cpu);
  pc = 0x12003b01; continue;
 }
 0x12003ae1 => {
  { cpu.sub32(cpu.r32(0xd0u32.wrapping_add(cpu.eax)), cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12003af0; continue; }
  pc = 0x12003ae9; continue;
 }
 0x12003ae9 => {
  cpu.push(0x12003aee); f_12002070(cpu);
  pc = 0x12003b01; continue;
 }
 0x12003af0 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x8u8); }
  if cpu.zf { pc = 0x12003afc; continue; }
  pc = 0x12003af5; continue;
 }
 0x12003af5 => {
  cpu.push(0x12003afa); f_120021f0(cpu);
  pc = 0x12003b01; continue;
 }
 0x12003afc => {
  cpu.push(0x12003b01); f_12002410(cpu);
  pc = 0x12003b01; continue;
 }
 0x12003b01 => {
  { let v: u32 = cpu.r32(0x12350738u32); cpu.esi = v; }
  cpu.push(0x12003b0c); f_12003100(cpu);
  cpu.push(0x12003b11); f_12003450(cpu);
  { cpu.sub32(cpu.r32(0x12350738u32), cpu.ebx); }
  if !cpu.zf { pc = 0x12003c02; continue; }
  pc = 0x12003b1d; continue;
 }
 0x12003b1d => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x12003b54; continue; }
  pc = 0x12003b27; continue;
 }
 0x12003b27 => {
  { let v = cpu.rf32(0x12350794u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x12003c02; continue; }
  pc = 0x12003b3e; continue;
 }
 0x12003b3e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x12003c02; continue; }
  pc = 0x12003b54; continue;
 }
 0x12003b54 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x12041180u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x18u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xd4u32.wrapping_add(cpu.ecx)); cpu.push(0x12003ba5); cpu.call(t);
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12003c02; continue; }
  pc = 0x12003bb9; continue;
 }
 0x12003bb9 => {
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.esp)), cpu.ebx); }
  if !cpu.zf { pc = 0x12003c02; continue; }
  pc = 0x12003bbf; continue;
 }
 0x12003bbf => {
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xacu32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x12003bfd); f_12003100(cpu);
  cpu.push(0x12003c02); f_12003450(cpu);
  pc = 0x12003c02; continue;
 }
 0x12003c02 => {
  cpu.push(0x12003c07); f_12003760(cpu);
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  cpu.push(0x12003c17); f_120340b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x68u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  cpu.push(0x12003c31); f_120340b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x68u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1235079cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  cpu.push(0x12003c4c); f_120340b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x68u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x12003c57; continue;
 }
 0x12003c57 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x54u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003c60); }
 let mut pc: u32 = 0x12003c60;
 loop { match pc {
 0x12003c60 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x12003cae; continue; }
  pc = 0x12003c71; continue;
 }
 0x12003c71 => {
  { let v: u32 = cpu.eax.wrapping_add(0x3e8u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12003c82; continue; }
  pc = 0x12003c7a; continue;
 }
 0x12003c7a => {
  { let v: u32 = 0xfffffc18u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12003c82; continue;
 }
 0x12003c82 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x12003cae; continue; }
  pc = 0x12003c8a; continue;
 }
 0x12003c8a => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x32u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12003c98; continue; }
  pc = 0x12003c93; continue;
 }
 0x12003c93 => {
  { let v: u32 = 0x32u32; cpu.eax = v; }
  pc = 0x12003c98; continue;
 }
 0x12003c98 => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x12003ca3); f_120038b0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if !cpu.zf { pc = 0x12003c8a; continue; }
  pc = 0x12003cae; continue;
 }
 0x12003cae => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003cc0); }
 let mut pc: u32 = 0x12003cc0;
 loop { match pc {
 0x12003cc0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1203f4b8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12003ce4); f_1202baa0(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x7cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x12003d0c); f_12033f10(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1204122cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x3ffu32; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x40u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x60u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x70u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x74u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003d80); }
 let mut pc: u32 = 0x12003d80;
 loop { match pc {
 0x12003d80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x12003d88); f_12003da0(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x12003d98; continue; }
  pc = 0x12003d8f; continue;
 }
 0x12003d8f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12003d95); f_1202ba70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x12003d98; continue;
 }
 0x12003d98 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003da0); }
 let mut pc: u32 = 0x12003da0;
 loop { match pc {
 0x12003da0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1203f4d8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12003df9; continue; }
  pc = 0x12003dcd; continue;
 }
 0x12003dcd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x12003df2; continue; }
  pc = 0x12003dd6; continue;
 }
 0x12003dd6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12003df2; continue; }
  pc = 0x12003dda; continue;
 }
 0x12003dda => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003de9; continue; }
  pc = 0x12003de0; continue;
 }
 0x12003de0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12003de6); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12003de9; continue;
 }
 0x12003de9 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12003def); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12003df2; continue;
 }
 0x12003df2 => {
  { let v: u32 = 0x0u32; cpu.w32(0x7cu32.wrapping_add(cpu.edi), v); }
  pc = 0x12003df9; continue;
 }
 0x12003df9 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12003e08); f_1202bad0(cpu);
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
pub fn f_12003e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003e20); }
 let mut pc: u32 = 0x12003e20;
 loop { match pc {
 0x12003e20 => {
  cpu.push(0x12003e25); f_12003e30(cpu);
  pc = 0x12003e50; continue;
 }
 0x12003e50 => {
  { let v = 0x12003e60u32; cpu.push(v); }
  cpu.push(0x12003e5a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003e30); }
 let mut pc: u32 = 0x12003e30;
 loop { match pc {
 0x12003e30 => {
  { let v = 0x12003da0u32; cpu.push(v); }
  { let v = 0x12003cc0u32; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = 0x1204bf48u32; cpu.push(v); }
  cpu.push(0x12003e4e); f_120344b9(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003e60); }
 let mut pc: u32 = 0x12003e60;
 loop { match pc {
 0x12003e60 => {
  { let v = 0x12003da0u32; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = 0x80u32; cpu.push(v); }
  { let v = 0x1204bf48u32; cpu.push(v); }
  cpu.push(0x12003e79); f_120345fa(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003e80); }
 let mut pc: u32 = 0x12003e80;
 loop { match pc {
 0x12003e80 => {
  cpu.push(0x12003e85); f_12003e90(cpu);
  pc = 0x12003eb0; continue;
 }
 0x12003eb0 => {
  { let v = 0x12003ec0u32; cpu.push(v); }
  cpu.push(0x12003eba); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003e90); }
 let mut pc: u32 = 0x12003e90;
 loop { match pc {
 0x12003e90 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1204bf38u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1204bf3cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1204bf40u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003ec0); }
 let mut pc: u32 = 0x12003ec0;
 loop { match pc {
 0x12003ec0 => {
  { let v: u32 = cpu.r32(0x1204bf38u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12003ed2; continue; }
  pc = 0x12003ec9; continue;
 }
 0x12003ec9 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12003ecf); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x12003ed2; continue;
 }
 0x12003ed2 => {
  { let v: u32 = 0x0u32; cpu.w32(0x1204bf38u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1204bf3cu32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1204bf40u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003f00); }
 let mut pc: u32 = 0x12003f00;
 loop { match pc {
 0x12003f00 => {
  { let v: u32 = cpu.r32(0x1204bf3cu32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { cpu.sub32(cpu.ebp, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x12003fd0; continue; }
  pc = 0x12003f19; continue;
 }
 0x12003f19 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1204bf38u32); cpu.ecx = v; }
  pc = 0x12003f23; continue;
 }
 0x12003f23 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12003f2b; continue; }
  pc = 0x12003f27; continue;
 }
 0x12003f27 => {
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12003f47; continue; }
  pc = 0x12003f2b; continue;
 }
 0x12003f2b => {
  { let v = 0x12044358u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x121a3a38u32); cpu.push(0x12003f38); cpu.call(t);
  { let v: u32 = cpu.r32(0x1204bf3cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1204bf38u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x12003f47; continue;
 }
 0x12003f47 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebx); }
  if cpu.zf { pc = 0x12003f59; continue; }
  pc = 0x12003f4f; continue;
 }
 0x12003f4f => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12003f23; continue; }
  pc = 0x12003f54; continue;
 }
 0x12003f54 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003f59 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x12003f79; continue; }
  pc = 0x12003f5d; continue;
 }
 0x12003f5d => {
  { let v = 0x12044330u32; cpu.push(v); }
  let t = cpu.r32(0x121a3a28u32); cpu.push(0x12003f68); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12003f71); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003f79 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12003fb7; continue; }
  pc = 0x12003f7d; continue;
 }
 0x12003f7d => {
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12003fb7; continue; }
  pc = 0x12003f81; continue;
 }
 0x12003f81 => {
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0x1204bf3cu32, v); }
  if (cpu.sf == cpu.of) { pc = 0x12003fc7; continue; }
  pc = 0x12003f8f; continue;
 }
 0x12003f8f => {
  pc = 0x12003f97; continue;
 }
 0x12003f91 => {
  { let v: u32 = cpu.r32(0x1204bf38u32); cpu.ecx = v; }
  pc = 0x12003f97; continue;
 }
 0x12003f97 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x1204bf3cu32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x12003f91; continue; }
  pc = 0x12003fa9; continue;
 }
 0x12003fa9 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12003faf); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12003fb7 => {
  { let v = 0x12044300u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x121a3a38u32); cpu.push(0x12003fc4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x12003fc7; continue;
 }
 0x12003fc7 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12003fcd); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x12003fd0; continue;
 }
 0x12003fd0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12003fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12003fe0); }
 let mut pc: u32 = 0x12003fe0;
 loop { match pc {
 0x12003fe0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1204bf3cu32); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x12004024; continue; }
  pc = 0x12003ff2; continue;
 }
 0x12003ff2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x12003ff6; continue;
 }
 0x12003ff6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12004002; continue; }
  pc = 0x12003ffa; continue;
 }
 0x12003ffa => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1204bf3cu32)); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12004012; continue; }
  pc = 0x12004002; continue;
 }
 0x12004002 => {
  { let v = 0x12044358u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x121a3a38u32); cpu.push(0x1200400f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x12004012; continue;
 }
 0x12004012 => {
  { let v: u32 = cpu.r32(0x1204bf38u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edi); }
  if cpu.zf { pc = 0x12004026; continue; }
  pc = 0x1200401f; continue;
 }
 0x1200401f => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12003ff6; continue; }
  pc = 0x12004024; continue;
 }
 0x12004024 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x12004026; continue;
 }
 0x12004026 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12004030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12004030); }
 let mut pc: u32 = 0x12004030;
 loop { match pc {
 0x12004030 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1200403e); f_12003fe0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x12004185; continue; }
  pc = 0x1200404b; continue;
 }
 0x1200404b => {
  { let v = 0x4858u32; cpu.push(v); }
  cpu.push(0x12004055); f_120346ee(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x1200406e; continue; }
  pc = 0x1200405e; continue;
 }
 0x1200405e => {
  { let v = 0x12044384u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x121a3a38u32); cpu.push(0x1200406b); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1200406e; continue;
 }
 0x1200406e => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = 0x1216u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = 0x1212u32; cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1200408e); f_120340b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x1204bf38u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x120040b3; continue; }
  pc = 0x1200409a; continue;
 }
 0x1200409a => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x1204bf40u32, v); }
  cpu.push(0x120040ab); f_120346ee(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1204bf38u32, v); }
  pc = 0x120040b3; continue;
 }
 0x120040b3 => {
  { let v: u32 = cpu.r32(0x1204bf3cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1204bf40u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x12004177; continue; }
  pc = 0x120040c7; continue;
 }
 0x120040c7 => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x120040f4; continue; }
  pc = 0x120040cd; continue;
 }
 0x120040cd => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120040da; continue; }
  pc = 0x120040d1; continue;
 }
 0x120040d1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120040d7); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x120040da; continue;
 }
 0x120040da => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1204bf38u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1204bf3cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1204bf40u32, v); }
  pc = 0x12004177; continue;
 }
 0x120040f4 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1200411b; continue; }
  pc = 0x120040f8; continue;
 }
 0x120040f8 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1204bf40u32, v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1200410b); f_120346ee(cpu);
  { let v: u32 = cpu.r32(0x1204bf3cu32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1204bf38u32, v); }
  pc = 0x12004177; continue;
 }
 0x1200411b => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1204bf40u32, v); }
  if (cpu.sf == cpu.of) { pc = 0x1200412f; continue; }
  pc = 0x12004127; continue;
 }
 0x12004127 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1204bf40u32, v); }
  pc = 0x1200412f; continue;
 }
 0x1200412f => {
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12004138); f_120346ee(cpu);
  { let v: u32 = cpu.r32(0x1204bf3cu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1204bf38u32, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12004163; continue; }
  pc = 0x1200414c; continue;
 }
 0x1200414c => {
  { let v: u32 = cpu.r32(0x1204bf38u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x1204bf3cu32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1200414c; continue; }
  pc = 0x12004163; continue;
 }
 0x12004163 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12004169); f_120344ae(cpu);
  { let v: u32 = cpu.r32(0x1204bf3cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1204bf38u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12004177; continue;
 }
 0x12004177 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x1204bf3cu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1204bf3cu32, v); }
  pc = 0x12004185; continue;
 }
 0x12004185 => {
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { let v: u32 = 0x3b9ac9ffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  pc = 0x12004195; continue;
 }
 0x12004195 => {
  { let v = (cpu.r32(0x0u32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x120041d1; continue; }
  pc = 0x120041a5; continue;
 }
 0x120041a5 => {
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x120041c1; continue; }
  pc = 0x120041b4; continue;
 }
 0x120041b4 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  cpu.push(0x120041bb); f_120340b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x120041c3; continue;
 }
 0x120041c1 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x120041c3; continue;
 }
 0x120041c3 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0xc0cu32); cpu.ebp = v; }
  { cpu.sub32(cpu.esi, 0x6u32); }
  if (cpu.sf != cpu.of) { pc = 0x12004195; continue; }
  pc = 0x120041cf; continue;
 }
 0x120041cf => {
  pc = 0x120041d5; continue;
 }
 0x120041d1 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x120041d5; continue;
 }
 0x120041d5 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x121f4458u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x121f4458u32)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12004210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12004210); }
 let mut pc: u32 = 0x12004210;
 loop { match pc {
 0x12004210 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1200421b); f_12003fe0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12004233; continue; }
  pc = 0x12004222; continue;
 }
 0x12004222 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x120443acu32; cpu.push(v); }
  let t = cpu.r32(0x121a3a28u32); cpu.push(0x1200422e); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12004233 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  if (cpu.sf == cpu.of) { pc = 0x12004276; continue; }
  pc = 0x1200423c; continue;
 }
 0x1200423c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = 0x18u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x12004276; continue;
 }
 0x12004276 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12004280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12004280); }
 let mut pc: u32 = 0x12004280;
 loop { match pc {
 0x12004280 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x78u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1200428d); f_12003fe0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x120043a4; continue; }
  pc = 0x1200429e; continue;
 }
 0x1200429e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x6u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x120042b1; continue;
 }
 0x120042b1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12004387; continue; }
  pc = 0x120042bb; continue;
 }
 0x120042bb => {
  { let v: u32 = cpu.r32(0x121f4458u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x18u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) / (cpu.r32(0x8u32.wrapping_add(cpu.edx)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1204116cu32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x120042f0; continue; }
  pc = 0x120042e5; continue;
 }
 0x120042e5 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x12004387; continue;
 }
 0x120042f0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12004387; continue; }
  pc = 0x12004303; continue;
 }
 0x12004303 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x12004306; continue;
 }
 0x12004306 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x18u32; cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ebx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x4u32; cpu.ebp = v; }
  pc = 0x1200431f; continue;
 }
 0x1200431f => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x12004321; continue;
 }
 0x12004321 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x24u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  cpu.push(0x12004337); f_120340b0(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x4u32); }
  if (cpu.sf != cpu.of) { pc = 0x12004321; continue; }
  pc = 0x12004340; continue;
 }
 0x12004340 => {
  { let v: u32 = cpu.edi.wrapping_add(0x18u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  if !cpu.zf { pc = 0x1200431f; continue; }
  pc = 0x12004349; continue;
 }
 0x12004349 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x121a3b10u32); cpu.push(0x12004366); cpu.call(t);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if (cpu.sf != cpu.of) { pc = 0x12004306; continue; }
  pc = 0x1200437f; continue;
 }
 0x1200437f => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  pc = 0x12004387; continue;
 }
 0x12004387 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xc0cu32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x120042b1; continue; }
  pc = 0x120043a0; continue;
 }
 0x120043a0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x120043a4; continue;
 }
 0x120043a4 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120043b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120043b0); }
 let mut pc: u32 = 0x120043b0;
 loop { match pc {
 0x120043b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x60u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.ecx = v; }
  pc = 0x12004473; continue;
 }
 0x12004473 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x18u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12004473; continue; }
  pc = 0x1200447d; continue;
 }
 0x1200447d => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x121a3b10u32); cpu.push(0x1200449a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x60u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120044b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120044b0); }
 let mut pc: u32 = 0x120044b0;
 loop { match pc {
 0x120044b0 => {
  pc = 0x120044c0; continue;
 }
 0x120044c0 => {
  { let v: u32 = 0x1204ff50u32; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x120044cc; continue;
 }
 0x120044cc => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x120044cc; continue; }
  pc = 0x120044da; continue;
 }
 0x120044da => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120044e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120044e0); }
 let mut pc: u32 = 0x120044e0;
 loop { match pc {
 0x120044e0 => {
  { let v: u32 = 0x0u32; cpu.w32(0x12050b48u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120044f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120044f0); }
 let mut pc: u32 = 0x120044f0;
 loop { match pc {
 0x120044f0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xbcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, 0x100u32); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12004905; continue; }
  pc = 0x1200453c; continue;
 }
 0x1200453c => {
  { let v: u32 = cpu.r32(0xe8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200456f; continue; }
  pc = 0x1200454e; continue;
 }
 0x1200454e => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1200456f; continue;
 }
 0x1200456f => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x84u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x120045ba); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0) / (cpu.r32(0xd8u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1200460c); f_12005e10(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1200463d; continue; }
  pc = 0x12004619; continue;
 }
 0x12004619 => {
  { let v = cpu.rf32(0x1204116cu32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1200463d; continue;
 }
 0x1200463d => {
  { let v: u32 = cpu.r32(0xd8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120048ea; continue; }
  pc = 0x12004657; continue;
 }
 0x12004657 => {
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0x100u32); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12004905; continue; }
  pc = 0x1200467f; continue;
 }
 0x1200467f => {
  cpu.push(0x12004684); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120046a8); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120046cc); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x4cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12004727); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xa8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1200477f); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120047c3); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xe4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = 0xa0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x12004811); f_12004fb0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xecu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xb8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x1200485c); f_12004fb0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xd8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x1200487e); f_12004970(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x1200489c); f_12004f80(cpu);
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x120048cf); f_12004930(cpu);
  { let v: u32 = cpu.r32(0xd8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x12004657; continue; }
  pc = 0x120048e3; continue;
 }
 0x120048e3 => {
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x120048ea; continue;
 }
 0x120048ea => {
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x12004905); f_12004950(cpu);
  pc = 0x12004905; continue;
 }
 0x12004905 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xbcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12004910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12004910); }
 let mut pc: u32 = 0x12004910;
 loop { match pc {
 0x12004910 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12004930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12004930); }
 let mut pc: u32 = 0x12004930;
 loop { match pc {
 0x12004930 => {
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
pub fn f_12004950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12004950); }
 let mut pc: u32 = 0x12004950;
 loop { match pc {
 0x12004950 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12004970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12004970); }
 let mut pc: u32 = 0x12004970;
 loop { match pc {
 0x12004970 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120049c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120049c0); }
 let mut pc: u32 = 0x120049c0;
 loop { match pc {
 0x120049c0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x100u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x94u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x98u32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0x121a3afcu32); cpu.push(0x12004a92); cpu.call(t);
  { let v: u32 = cpu.r32(0x1204ff48u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1204ff4cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1204ff50u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12004f4b; continue; }
  pc = 0x12004ad0; continue;
 }
 0x12004ad0 => {
  { let v = cpu.rf32(0x114u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x1204ff54u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x12004ae5; continue;
 }
 0x12004ae5 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x121f4968u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4964u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4960u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xa4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12004b42); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.rf32(0x7cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4968u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x7cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4964u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x7cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4960u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xbcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12004b8c); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12004beb); f_12005e10(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12004c1c; continue; }
  pc = 0x12004bf8; continue;
 }
 0x12004bf8 => {
  { let v = cpu.rf32(0x1204116cu32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x12004c1c; continue;
 }
 0x12004c1c => {
  { let v: u32 = cpu.r32(0x114u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xf0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x12004c4c); f_12004fb0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xe0u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x12004c87); f_12004970(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x12004ca5); f_12004930(cpu);
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x108u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x12004cd0); f_12004fb0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xbcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x12004cff); f_12004970(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x12004d1d); f_12004930(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12004e42; continue; }
  pc = 0x12004d29; continue;
 }
 0x12004d29 => {
  { let v: u32 = cpu.r32(0x114u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xccu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x12004d57); f_12004fb0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xecu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x12004d92); f_12004970(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x12004db3); f_12004930(cpu);
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xfcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x12004dde); f_12004fb0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x11cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x12004e19); f_12004970(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x98u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x12004e3a); f_12004930(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  pc = 0x12004e42; continue;
 }
 0x12004e42 => {
  { let v: u32 = cpu.r32(0x118u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x12004ed2); f_120043b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x30u32); cpu.esp = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x12004ee8); f_12004930(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x12004f0d); f_12004930(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x98u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x12004f32); f_12004930(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xcu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x12004ae5; continue; }
  pc = 0x12004f4b; continue;
 }
 0x12004f4b => {
  { cpu.and8(cpu.r8(0x124u32.wrapping_add(cpu.esp)), 0x4u8); }
  if cpu.zf { pc = 0x12004f6a; continue; }
  pc = 0x12004f55; continue;
 }
 0x12004f55 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12004f67); f_12004280(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x12004f6a; continue;
 }
 0x12004f6a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x100u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12004f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12004f80); }
 let mut pc: u32 = 0x12004f80;
 loop { match pc {
 0x12004f80 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12004fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12004fb0); }
 let mut pc: u32 = 0x12004fb0;
 loop { match pc {
 0x12004fb0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12005000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12005000); }
 let mut pc: u32 = 0x12005000;
 loop { match pc {
 0x12005000 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x11cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x12cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x178u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x12005636; continue; }
  pc = 0x120050d6; continue;
 }
 0x120050d6 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120050dc); f_12005650(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x179u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(0x2a0u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120050ef); f_120222d0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x121a3afcu32); cpu.push(0x120050f6); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0x540u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x12005108; continue;
 }
 0x12005108 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041238u32); cpu.set_st(0, v); }
  cpu.push(0x12005115); f_120340b0(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x94u32.wrapping_add(cpu.esp).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, 0x4u32); }
  if (cpu.sf != cpu.of) { pc = 0x12005108; continue; }
  pc = 0x12005125; continue;
 }
 0x12005125 => {
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x12005636; continue; }
  pc = 0x12005133; continue;
 }
 0x12005133 => {
  { let v: u32 = cpu.r32(0x1204ff48u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1204ff4cu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1204ff50u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12005636; continue; }
  pc = 0x1200516a; continue;
 }
 0x1200516a => {
  { let v: u32 = 0x1204ff54u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  pc = 0x12005172; continue;
 }
 0x12005172 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.st(0) - cpu.rf32(0x121f4968u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4964u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4960u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x108u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120051cc); f_12004910(cpu);
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x121f4968u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4964u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4960u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xd8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12005216); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12005275); f_12005e10(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x120052a6; continue; }
  pc = 0x12005282; continue;
 }
 0x12005282 => {
  { let v = cpu.rf32(0x1204116cu32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x120052a6; continue;
 }
 0x120052a6 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xc0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x120052da); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0xa4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xa0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xa0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xf0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12005330); f_12004910(cpu);
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xacu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x120u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1200538c); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xd8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x120053c7); f_12004970(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x120053e5); f_12004930(cpu);
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x12005510; continue; }
  pc = 0x120053f1; continue;
 }
 0x120053f1 => {
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xe8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x1200541e); f_12004fb0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x108u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x12005459); f_12004970(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1200547a); f_12004930(cpu);
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x118u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x120054ac); f_12004fb0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x138u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x120054e7); f_12004970(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x12005508); f_12004930(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  pc = 0x12005510; continue;
 }
 0x12005510 => {
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x98u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x120055b4); f_120043b0(cpu);
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x120055d6); f_12004930(cpu);
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x120055ef); f_12004930(cpu);
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x12005614); f_12004930(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xcu32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x12005172; continue; }
  pc = 0x12005636; continue;
 }
 0x12005636 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x11cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12005650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12005650); }
 let mut pc: u32 = 0x12005650;
 loop { match pc {
 0x12005650 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xc0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x12050b48u32, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x3ffu32); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x94u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x98u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xa0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xa4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xa8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x120057d2; continue; }
  pc = 0x120057b9; continue;
 }
 0x120057b9 => {
  { let v = 0x120443d8u32; cpu.push(v); }
  let t = cpu.r32(0x121a3a28u32); cpu.push(0x120057c4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xc0u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120057d2 => {
  { let v: u32 = cpu.r32(0x51cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x56cu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x520u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x524u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x121f56c0u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x12005cdd; continue; }
  pc = 0x1200580b; continue;
 }
 0x1200580b => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3ffu32); }
  if !cpu.zf { pc = 0x12005832; continue; }
  pc = 0x12005819; continue;
 }
 0x12005819 => {
  { let v = 0x120443d8u32; cpu.push(v); }
  let t = cpu.r32(0x121a3a28u32); cpu.push(0x12005824); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xc0u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12005832 => {
  { let v: u32 = cpu.r32(0x51cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, 0x56cu32); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x520u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x524u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x121f56c0u32); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.ecx); }
  if !cpu.zf { pc = 0x12005cdd; continue; }
  pc = 0x12005865; continue;
 }
 0x12005865 => {
  { cpu.sub32(cpu.r32(0xa4u32.wrapping_add(cpu.esi)), 0x3ffu32); }
  if !cpu.zf { pc = 0x1200588a; continue; }
  pc = 0x12005871; continue;
 }
 0x12005871 => {
  { let v = 0x120443d8u32; cpu.push(v); }
  let t = cpu.r32(0x121a3a28u32); cpu.push(0x1200587c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xc0u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200588a => {
  { let v: u32 = cpu.r32(0x51cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x520u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x524u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1204ff48u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1204ff4cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1204ff50u32, v); }
  pc = 0x120058cf; continue;
 }
 0x120058cf => {
  { let v: u32 = 0xa0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x98u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x12005934); f_12005cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x30u32); cpu.esp = v; }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x64u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x7cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x12005996); f_12005cf0(cpu);
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x30u32); cpu.esp = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x100u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x12005cdd; continue; }
  pc = 0x120059ae; continue;
 }
 0x120059ae => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xccu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xacu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xb0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xc0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xbcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3ffu32); }
  if cpu.zf { pc = 0x12005b78; continue; }
  pc = 0x12005b00; continue;
 }
 0x12005b00 => {
  { let v: u32 = cpu.r32(0x3d8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x12005b78; continue; }
  pc = 0x12005b0a; continue;
 }
 0x12005b0a => {
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x56cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x121f56c0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x3d8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12005cdd; continue; }
  pc = 0x12005b25; continue;
 }
 0x12005b25 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x51cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x520u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x524u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x120058cf; continue;
 }
 0x12005b78 => {
  { let v: u32 = 0x70u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xd8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x12005be0); f_12005cf0(cpu);
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x12050b48u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12050b48u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1204ff48u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x12005cdd; continue;
 }
 0x12005cdd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xc0u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12005cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12005cf0); }
 let mut pc: u32 = 0x12005cf0;
 loop { match pc {
 0x12005cf0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1204121cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12005e10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12005e10); }
 let mut pc: u32 = 0x12005e10;
 loop { match pc {
 0x12005e10 => {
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
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12005e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12005e40); }
 let mut pc: u32 = 0x12005e40;
 loop { match pc {
 0x12005e40 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x164u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x4u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xa0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd0u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x12005ec5; continue; }
  pc = 0x12005e9e; continue;
 }
 0x12005e9e => {
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12005eb3); f_12004030(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x9cu32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1200690a; continue; }
  pc = 0x12005ec5; continue;
 }
 0x12005ec5 => {
  { let v: u32 = cpu.r32(0x198u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x121a3b3cu32); cpu.push(0x12005ed3); cpu.call(t);
  { let v = cpu.rf32(0x18cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x180u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x188u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x188u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12005f18); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0) / (cpu.r32(0x190u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12005f6a); f_12005e10(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12005f9b; continue; }
  pc = 0x12005f77; continue;
 }
 0x12005f77 => {
  { let v = cpu.rf32(0x1204116cu32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x48u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x12005f9b; continue;
 }
 0x12005f9b => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4968u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4964u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4960u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12005fd9); f_12004910(cpu);
  { let v = cpu.rf32(0x188u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x121f4968u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x188u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4964u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x188u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4960u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006029); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006088); f_12005e10(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x120060b9; continue; }
  pc = 0x12006095; continue;
 }
 0x12006095 => {
  { let v = cpu.rf32(0x1204116cu32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x120060b9; continue;
 }
 0x120060b9 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x19cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120060f1); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xc8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1200613e); f_12004910(cpu);
  { let v = cpu.rf32(0x19cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006196); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x17cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xc8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120061e3); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x98u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x94u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x178u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1200690a; continue; }
  pc = 0x12006245; continue;
 }
 0x12006245 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x198u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax & 0x400u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xccu32.wrapping_add(cpu.esp), v); }
  pc = 0x12006261; continue;
 }
 0x1200625d => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x12006261; continue;
 }
 0x12006261 => {
  { let v = (cpu.r32(0x54u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x144u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006291); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xacu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0xb4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xb0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xb0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x174u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120062e7); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x180u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xbcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0xc0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x180u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xbcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x180u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0xbcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x168u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006346); f_12004910(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.ebp, cpu.ecx); }
  { let v: u32 = cpu.esi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x12006464; continue; }
  pc = 0x1200637d; continue;
 }
 0x1200637d => {
  { let v: u32 = cpu.r32(0x1b0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if cpu.zf { pc = 0x120063a9; continue; }
  pc = 0x12006389; continue;
 }
 0x12006389 => {
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + (cpu.r32(0x121f4458u32) as i32 as f64); cpu.set_st(0, v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x190u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x12006460; continue;
 }
 0x120063a9 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12006416; continue; }
  pc = 0x120063ae; continue;
 }
 0x120063ae => {
  { let v = (cpu.r32(0x121f4458u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x121a3b28u32); cpu.push(0x120063c1); cpu.call(t);
  { let v = cpu.st(0) * cpu.rf32(0x1a0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x121f4458u32) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x121a3b28u32); cpu.push(0x120063e9); cpu.call(t);
  { let v = cpu.st(0) * cpu.rf32(0x1a0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x121f4458u32) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x121a3b28u32); cpu.push(0x12006411); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x12006455; continue;
 }
 0x12006416 => {
  { let v = 0x120442fcu32; cpu.push(v); }
  cpu.push(0x12006420); f_120319e0(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x194u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = 0x120442fcu32; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006439); f_120319e0(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x198u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = 0x120442fcu32; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006452); f_120319e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x12006455; continue;
 }
 0x12006455 => {
  { let v = cpu.st(0) * cpu.rf32(0x190u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x12006460; continue;
 }
 0x12006460 => {
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x12006464; continue;
 }
 0x12006464 => {
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4968u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4964u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4960u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x150u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1200649a); f_12004910(cpu);
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x121f4968u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4964u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4960u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x15cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120064e4); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x90u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x8cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x88u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x90u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x88u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1200655e); f_12005e10(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1200658f; continue; }
  pc = 0x1200656b; continue;
 }
 0x1200656b => {
  { let v = cpu.rf32(0x1204116cu32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1200658f; continue;
 }
 0x1200658f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xf8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xf0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x110u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xf4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xd8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x108u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xdcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xe0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x120u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x124u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x128u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if cpu.zf { pc = 0x120066d1; continue; }
  pc = 0x12006668; continue;
 }
 0x12006668 => {
  { let v = (cpu.r32(0xd0u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = 0x3f800000u32; cpu.w32(0xe8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x100u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x58u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x118u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xe4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xfcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x114u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x12cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1200671e; continue;
 }
 0x120066d1 => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0xe4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0xe8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xfcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x100u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x114u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x118u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1200671e; continue;
 }
 0x1200671e => {
  { let v = cpu.rf32(0x1b8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0x0u32; cpu.w32(0x130u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x12006745; continue; }
  pc = 0x1200673d; continue;
 }
 0x1200673d => {
  { let v = cpu.rf32(0x1204116cu32); cpu.fpush(v); }
  pc = 0x12006757; continue;
 }
 0x12006745 => {
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1b8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x1b4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x12006757; continue;
 }
 0x12006757 => {
  { let v: u32 = 0xecu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x4u32; cpu.ebp = v; }
  pc = 0x12006763; continue;
 }
 0x12006763 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x12006765; continue;
 }
 0x12006765 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x58u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  cpu.push(0x12006779); f_120340b0(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x4u32); }
  if (cpu.sf != cpu.of) { pc = 0x12006765; continue; }
  pc = 0x12006782; continue;
 }
 0x12006782 => {
  { let v: u32 = cpu.edi.wrapping_add(0x18u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  if !cpu.zf { pc = 0x12006763; continue; }
  pc = 0x12006788; continue;
 }
 0x12006788 => {
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if cpu.zf { pc = 0x120067d1; continue; }
  pc = 0x12006795; continue;
 }
 0x12006795 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xacu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xe0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x120067cc); f_12004210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x120067f4; continue;
 }
 0x120067d1 => {
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x19cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0xd8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x121a3b10u32); cpu.push(0x120067f1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x120067f4; continue;
 }
 0x120067f4 => {
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12006865; continue; }
  pc = 0x12006808; continue;
 }
 0x12006808 => {
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xc0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xc4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xc0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xc4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x78u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x12006869; continue;
 }
 0x12006865 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x12006869; continue;
 }
 0x12006869 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x7cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x80u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x84u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x94u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x98u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x9cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1200625d; continue; }
  pc = 0x12006909; continue;
 }
 0x12006909 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1200690a; continue;
 }
 0x1200690a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x164u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12006920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12006920); }
 let mut pc: u32 = 0x12006920;
 loop { match pc {
 0x12006920 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x1c8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x121a3b78u32); cpu.push(0x1200693b); cpu.call(t);
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x64u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x121a3b90u32); cpu.push(0x12006951); cpu.call(t);
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  cpu.push(0x12006961); f_120340b0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = 0x5bu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x6cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.edi = v; }
  pc = 0x1200697d; continue;
 }
 0x1200697d => {
  cpu.push(0x12006982); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xfffffffcu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x1200697d; continue; }
  pc = 0x120069ac; continue;
 }
 0x120069ac => {
  { let v = cpu.rf32(0x12041108u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x1e0u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x120069bf; continue;
 }
 0x120069bb => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x120069bf; continue;
 }
 0x120069bf => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12006d11; continue; }
  pc = 0x120069d0; continue;
 }
 0x120069d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1e4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x120069fd; continue;
 }
 0x120069fd => {
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x48u32.wrapping_add(cpu.ebx))); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xfffffffcu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x120069fd; continue; }
  pc = 0x12006a1a; continue;
 }
 0x12006a1a => {
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x1f4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1f0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1ecu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x18u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) - cpu.rf32(0x1cu32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) / cpu.rf32(0x1e8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x1e8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041158u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12006be6; continue; }
  pc = 0x12006ae7; continue;
 }
 0x12006ae7 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x12041258u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12006be6; continue; }
  pc = 0x12006afc; continue;
 }
 0x12006afc => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ebp = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x12006b16; continue;
 }
 0x12006b16 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x3cu32.wrapping_add(cpu.ebx)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12006b5e; continue; }
  pc = 0x12006b25; continue;
 }
 0x12006b25 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  cpu.push(0x12006b34); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041250u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)), v); cpu.fpop(); }
  pc = 0x12006bd2; continue;
 }
 0x12006b5e => {
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12006ba5; continue; }
  pc = 0x12006b6e; continue;
 }
 0x12006b6e => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x3cu32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  cpu.push(0x12006b7b); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041248u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(1)), v); cpu.fpop(); }
  pc = 0x12006bd2; continue;
 }
 0x12006ba5 => {
  cpu.push(0x12006baa); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041248u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)), v); cpu.fpop(); }
  pc = 0x12006bd2; continue;
 }
 0x12006bd2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x12006b16; continue; }
  pc = 0x12006be4; continue;
 }
 0x12006be4 => {
  pc = 0x12006c57; continue;
 }
 0x12006be6 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edi = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ebp = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  pc = 0x12006bf9; continue;
 }
 0x12006bf9 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x40u32.wrapping_add(cpu.ebx)); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x12006c23; continue; }
  pc = 0x12006c08; continue;
 }
 0x12006c08 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0xbe4ccccdu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041240u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  pc = 0x12006c51; continue;
 }
 0x12006c23 => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x12006c4a; continue; }
  pc = 0x12006c33; continue;
 }
 0x12006c33 => {
  { let v = (cpu.r32(0x1cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = 0x3e4ccccdu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v = cpu.st(0) * cpu.rf64(0x12041240u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  pc = 0x12006c51; continue;
 }
 0x12006c4a => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x12006c51; continue;
 }
 0x12006c51 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.zf { pc = 0x12006bf9; continue; }
  pc = 0x12006c57; continue;
 }
 0x12006c57 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xb0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1e4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xbcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xc0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.push(0x12006c8e); f_12031c10(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x110u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12006cec); f_12032590(cpu);
  { let v: u32 = 0x7cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x121a3b04u32); cpu.push(0x12006cf7); cpu.call(t);
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x120069bb; continue; }
  pc = 0x12006d0f; continue;
 }
 0x12006d0f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x12006d11; continue;
 }
 0x12006d11 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1c8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12006d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12006d20); }
 let mut pc: u32 = 0x12006d20;
 loop { match pc {
 0x12006d20 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x9cu32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1204bfb4u32; cpu.esi = v; }
  { let v: u32 = 0x80u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x12006d36; continue;
 }
 0x12006d36 => {
  { let v: u32 = cpu.r32(0xffffffa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200710d; continue; }
  pc = 0x12006d41; continue;
 }
 0x12006d41 => {
  { let v: u32 = cpu.r32(0xffffffa4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x121f4458u32); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x1200710d; continue; }
  pc = 0x12006d52; continue;
 }
 0x12006d52 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf32(0xfffffff0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  pc = 0x12006d61; continue;
 }
 0x12006d61 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  cpu.push(0x12006d76); f_120340b0(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x4u32); }
  if (cpu.sf != cpu.of) { pc = 0x12006d61; continue; }
  pc = 0x12006d80; continue;
 }
 0x12006d80 => {
  { cpu.and8(cpu.r8(0xffffffc8u32.wrapping_add(cpu.esi)), 0x20u8); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if cpu.zf { pc = 0x12006dd0; continue; }
  pc = 0x12006d88; continue;
 }
 0x12006d88 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12006dd0; continue; }
  pc = 0x12006d8d; continue;
 }
 0x12006d8d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xffffffc8u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x12006dcb; continue; }
  pc = 0x12006da1; continue;
 }
 0x12006da1 => {
  cpu.push(0x12006da6); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * (cpu.r32(0x0u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0) + (cpu.r32(0x121f4458u32) as i32 as f64); cpu.set_st(0, v); }
  cpu.push(0x12006dc6); f_120340b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.esi), v); }
  pc = 0x12006dd0; continue;
 }
 0x12006dcb => {
  { let v: u32 = cpu.ebp.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xfffffffcu32.wrapping_add(cpu.esi), v); }
  pc = 0x12006dd0; continue;
 }
 0x12006dd0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120070fb; continue; }
  pc = 0x12006ddb; continue;
 }
 0x12006ddb => {
  { cpu.and8(cpu.r8(0xffffffc8u32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x12006df1; continue; }
  pc = 0x12006de1; continue;
 }
 0x12006de1 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x121f4458u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x120070fb; continue; }
  pc = 0x12006df1; continue;
 }
 0x12006df1 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x121f4458u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1200712e; continue; }
  pc = 0x12006e0a; continue;
 }
 0x12006e0a => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x12006eaf; continue; }
  pc = 0x12006e15; continue;
 }
 0x12006e15 => {
  { let v = cpu.rf32(0xffffffa8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xffffffb4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xffffffacu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xffffffb8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xffffffb0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xffffffbcu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006e40); f_12032070(cpu);
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12006e56); f_12031c10(cpu);
  { let v: u32 = 0x84u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xacu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xa4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12006e7b); f_120326c0(cpu);
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0xa0u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xbcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xffffff94u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12006ea7); f_12006920(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x38u32); cpu.esp = v; }
  pc = 0x1200712e; continue;
 }
 0x12006eaf => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x1200708b; continue; }
  pc = 0x12006eb7; continue;
 }
 0x12006eb7 => {
  { let v = cpu.rf32(0xffffffa8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xffffffb4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xffffffacu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xffffffb8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xffffffb0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xffffffbcu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006ee2); f_12032070(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120070f5; continue; }
  pc = 0x12006ef6; continue;
 }
 0x12006ef6 => {
  cpu.push(0x12006efb); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006f1f); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12006f43); f_120346fc(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x38u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x12041234u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.st(0) - cpu.rf64(0x12041120u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0xfffffff8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x60u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x64u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x60u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x54u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x64u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x58u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = (cpu.r32(0xffffffdcu32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x1200707a); f_12005e40(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x48u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x12006ef6; continue; }
  pc = 0x12007089; continue;
 }
 0x12007089 => {
  pc = 0x120070f5; continue;
 }
 0x1200708b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = (cpu.r32(0xffffffdcu32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffffb4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffa8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x120070f2); f_12005e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x48u32); cpu.esp = v; }
  pc = 0x120070f5; continue;
 }
 0x120070f5 => {
  { cpu.and8(cpu.r8(0xffffffc8u32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x1200712e; continue; }
  pc = 0x120070fb; continue;
 }
 0x120070fb => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12007108); f_12004280(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1200712e; continue;
 }
 0x1200710d => {
  { let v: u32 = cpu.r32(0xffffffa4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200712e; continue; }
  pc = 0x12007114; continue;
 }
 0x12007114 => {
  { let v: u32 = cpu.r32(0xffffff9cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1200711d); f_12003f00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x3ffu32; cpu.w32(0xffffff9cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xffffffa4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1200712e; continue;
 }
 0x1200712e => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x80u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x12006d36; continue; }
  pc = 0x12007143; continue;
 }
 0x12007143 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x9cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007150); }
 let mut pc: u32 = 0x12007150;
 loop { match pc {
 0x12007150 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200716b; continue; }
  pc = 0x12007156; continue;
 }
 0x12007156 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1200716b; continue; }
  pc = 0x1200715e; continue;
 }
 0x1200715e => {
  { cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x1200716b; continue; }
  pc = 0x12007163; continue;
 }
 0x12007163 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1200716b => {
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007170); }
 let mut pc: u32 = 0x12007170;
 loop { match pc {
 0x12007170 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200717a; continue; }
  pc = 0x12007176; continue;
 }
 0x12007176 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1200717a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007180); }
 let mut pc: u32 = 0x12007180;
 loop { match pc {
 0x12007180 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120071b5; continue; }
  pc = 0x1200718a; continue;
 }
 0x1200718a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x120071af; continue; }
  pc = 0x12007193; continue;
 }
 0x12007193 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120071af; continue; }
  pc = 0x12007197; continue;
 }
 0x12007197 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120071a6; continue; }
  pc = 0x1200719d; continue;
 }
 0x1200719d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120071a3); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x120071a6; continue;
 }
 0x120071a6 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120071ac); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x120071af; continue;
 }
 0x120071af => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x120071b5; continue;
 }
 0x120071b5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120071c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120071c0); }
 let mut pc: u32 = 0x120071c0;
 loop { match pc {
 0x120071c0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x120071d2); f_12033f10(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120071e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120071e0); }
 let mut pc: u32 = 0x120071e0;
 loop { match pc {
 0x120071e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x1200723e; continue; }
  pc = 0x120071f2; continue;
 }
 0x120071f2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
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
  cpu.push(0x1200720f); f_12033f10(cpu);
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
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1200723e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x12007249); f_12033f10(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007260); }
 let mut pc: u32 = 0x12007260;
 loop { match pc {
 0x12007260 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.ecx))); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007280); }
 let mut pc: u32 = 0x12007280;
 loop { match pc {
 0x12007280 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1203f4f8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x120072b7; continue; }
  pc = 0x120072b2; continue;
 }
 0x120072b2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x120072b9; continue;
 }
 0x120072b7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x120072b9; continue;
 }
 0x120072b9 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120072c8; continue; }
  pc = 0x120072c1; continue;
 }
 0x120072c1 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120072d1; continue; }
  pc = 0x120072c5; continue;
 }
 0x120072c5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  pc = 0x120072c8; continue;
 }
 0x120072c8 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120072d3; continue; }
  pc = 0x120072cc; continue;
 }
 0x120072cc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x120072d5; continue;
 }
 0x120072d1 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x120072d3; continue;
 }
 0x120072d3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x120072d5; continue;
 }
 0x120072d5 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x120072e8; continue; }
  pc = 0x120072dd; continue;
 }
 0x120072dd => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120072e6; continue; }
  pc = 0x120072e1; continue;
 }
 0x120072e1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  pc = 0x120072e8; continue;
 }
 0x120072e6 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x120072e8; continue;
 }
 0x120072e8 => {
  { let v: u32 = cpu.sub32(cpu.edi, cpu.ebx); cpu.edi = v; }
  if !cpu.sf { pc = 0x120072ee; continue; }
  pc = 0x120072ec; continue;
 }
 0x120072ec => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x120072ee; continue;
 }
 0x120072ee => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x120072fb); f_12033f10(cpu);
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12007328; continue; }
  pc = 0x12007301; continue;
 }
 0x12007301 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x12007303; continue;
 }
 0x12007303 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12007317; continue; }
  pc = 0x12007307; continue;
 }
 0x12007307 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x12007317; continue; }
  pc = 0x1200730b; continue;
 }
 0x1200730b => {
  { cpu.sub32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esi))); }
  if (cpu.sf == cpu.of) { pc = 0x12007317; continue; }
  pc = 0x12007310; continue;
 }
 0x12007310 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x12007319; continue;
 }
 0x12007317 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x12007319; continue;
 }
 0x12007319 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  if (cpu.sf != cpu.of) { pc = 0x12007303; continue; }
  pc = 0x12007328; continue;
 }
 0x12007328 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x12007364; continue; }
  pc = 0x12007343; continue;
 }
 0x12007343 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x12007364; continue; }
  pc = 0x1200734c; continue;
 }
 0x1200734c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200735b; continue; }
  pc = 0x12007352; continue;
 }
 0x12007352 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12007358); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1200735b; continue;
 }
 0x1200735b => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12007361); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12007364; continue;
 }
 0x12007364 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007380); }
 let mut pc: u32 = 0x12007380;
 loop { match pc {
 0x12007380 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x12007392); f_12033f10(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120073c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120073c0); }
 let mut pc: u32 = 0x120073c0;
 loop { match pc {
 0x120073c0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x1204441cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x120073e8); f_1203471e(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x12007408); f_12033f10(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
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
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007440); }
 let mut pc: u32 = 0x12007440;
 loop { match pc {
 0x12007440 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x12044424u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x12007463); f_1203471e(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12007483); f_12033f10(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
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
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120074c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120074c0); }
 let mut pc: u32 = 0x120074c0;
 loop { match pc {
 0x120074c0 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x120074e3; continue; }
  pc = 0x120074d1; continue;
 }
 0x120074d1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x12007558; continue;
 }
 0x120074e3 => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x78u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = 0x12044428u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x6180001u32; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x12196264u32; cpu.push(v); }
  { let v = 0x12196264u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x9cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x9cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12007541); f_120247f0(cpu);
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x12007558; continue;
 }
 0x12007558 => {
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x120075cb; continue; }
  pc = 0x12007567; continue;
 }
 0x12007567 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0x1204bf48u32; cpu.esi = v; }
  pc = 0x1200756e; continue;
 }
 0x1200756e => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x120075bc; continue; }
  pc = 0x12007579; continue;
 }
 0x12007579 => {
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x120075bc; continue; }
  pc = 0x12007584; continue;
 }
 0x12007584 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x12007589; continue;
 }
 0x12007589 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x120075ae; continue; }
  pc = 0x12007592; continue;
 }
 0x12007592 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x120075aa; continue; }
  pc = 0x12007596; continue;
 }
 0x12007596 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x120075ae; continue; }
  pc = 0x120075a0; continue;
 }
 0x120075a0 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x2u32); cpu.ebp = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x12007589; continue; }
  pc = 0x120075aa; continue;
 }
 0x120075aa => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x120075b3; continue;
 }
 0x120075ae => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x120075b3; continue;
 }
 0x120075b3 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x120075f7; continue; }
  pc = 0x120075bc; continue;
 }
 0x120075bc => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x80u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, 0x80u32); }
  if (cpu.sf != cpu.of) { pc = 0x1200756e; continue; }
  pc = 0x120075cb; continue;
 }
 0x120075cb => {
  { let v: u32 = cpu.r32(0x121f4458u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1204bf48u32; cpu.ebp = v; }
  pc = 0x120075d8; continue;
 }
 0x120075d8 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x12007734; continue; }
  pc = 0x120075e1; continue;
 }
 0x120075e1 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x80u32); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x80u32); }
  if (cpu.sf != cpu.of) { pc = 0x120075d8; continue; }
  pc = 0x120075ef; continue;
 }
 0x120075ef => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x120075f7 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x121f4458u32); cpu.ecx = v; }
  { let v = (cpu.r32(0x88u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = (cpu.r32(0x8cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  let t = cpu.r32(0x121a3afcu32); cpu.push(0x1200764e); cpu.call(t);
  { let v = (cpu.r32(0x80u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x60u32.wrapping_add(cpu.esi), v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  { let v: u32 = cpu.edx; cpu.w32(0x64u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x120076bc; continue; }
  pc = 0x120076a8; continue;
 }
 0x120076a8 => {
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041238u32); cpu.set_st(0, v); }
  cpu.push(0x120076b7); f_120340b0(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x53u32.wrapping_add(cpu.esi), v); }
  pc = 0x120076c2; continue;
 }
 0x120076bc => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x53u32.wrapping_add(cpu.esi), v); }
  pc = 0x120076c2; continue;
 }
 0x120076c2 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x53u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x7cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041268u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * (cpu.r32(0x7cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  cpu.push(0x120076e7); f_120340b0(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x50u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x120076c2; continue; }
  pc = 0x120076f1; continue;
 }
 0x120076f1 => {
  { let v = cpu.rf32(0xb0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) / (cpu.r32(0x44u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12007734 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = (cpu.r32(0x88u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x8cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x121a3afcu32); cpu.push(0x1200778c); cpu.call(t);
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = (cpu.r32(0x80u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x58u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x60u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ebx; cpu.w32(0x54u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x64u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.w32(0x70u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x6cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x78u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x7cu32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1200780b; continue; }
  pc = 0x120077f0; continue;
 }
 0x120077f0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x120077fa); f_12033f10(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x120078a3; continue;
 }
 0x1200780b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200785c; continue; }
  pc = 0x12007811; continue;
 }
 0x12007811 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x120078a3; continue; }
  pc = 0x12007819; continue;
 }
 0x12007819 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x12007820); f_12033e80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1200785c; continue; }
  pc = 0x12007828; continue;
 }
 0x12007828 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1200785c; continue; }
  pc = 0x12007831; continue;
 }
 0x12007831 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1200784d; continue; }
  pc = 0x1200783d; continue;
 }
 0x1200783d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1200783d; continue; }
  pc = 0x1200784d; continue;
 }
 0x1200784d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x120078a3; continue;
 }
 0x1200785c => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x12007879); f_12033f10(cpu);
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
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x120078a3; continue;
 }
 0x120078a3 => {
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1204116cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x120078cc; continue; }
  pc = 0x120078bb; continue;
 }
 0x120078bb => {
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041238u32); cpu.set_st(0, v); }
  cpu.push(0x120078ca); f_120340b0(cpu);
  pc = 0x120078cf; continue;
 }
 0x120078cc => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x120078cf; continue;
 }
 0x120078cf => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x53u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x120078d4; continue;
 }
 0x120078d4 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x53u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x7cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041268u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * (cpu.r32(0x7cu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  cpu.push(0x120078f9); f_120340b0(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x50u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebp.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x120078d4; continue; }
  pc = 0x12007903; continue;
 }
 0x12007903 => {
  { let v = cpu.rf32(0xb0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) / (cpu.r32(0x44u32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0x74u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007950); }
 let mut pc: u32 = 0x12007950;
 loop { match pc {
 0x12007950 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x12044434u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x12007973); f_1203471e(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x12007993); f_12033f10(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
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
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120079d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120079d0); }
 let mut pc: u32 = 0x120079d0;
 loop { match pc {
 0x120079d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12007a39; continue; }
  pc = 0x120079dc; continue;
 }
 0x120079dc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x120079ea; continue; }
  pc = 0x120079e5; continue;
 }
 0x120079e5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x120079ec; continue;
 }
 0x120079ea => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x120079ec; continue;
 }
 0x120079ec => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12007a07); f_12033f10(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x12007a39; continue;
 }
 0x12007a39 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007a40); }
 let mut pc: u32 = 0x12007a40;
 loop { match pc {
 0x12007a40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12007a52; continue; }
  pc = 0x12007a4d; continue;
 }
 0x12007a4d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x12007a54; continue;
 }
 0x12007a52 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x12007a54; continue;
 }
 0x12007a54 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12007a63; continue; }
  pc = 0x12007a5e; continue;
 }
 0x12007a5e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x12007a65; continue;
 }
 0x12007a63 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x12007a65; continue;
 }
 0x12007a65 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12007a74); f_12033f10(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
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
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007ab0); }
 let mut pc: u32 = 0x12007ab0;
 loop { match pc {
 0x12007ab0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x12007ab8); f_12033e80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12007ad3; continue; }
  pc = 0x12007abe; continue;
 }
 0x12007abe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x12007ad3; continue; }
  pc = 0x12007ac6; continue;
 }
 0x12007ac6 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.esi))); }
  if (cpu.sf == cpu.of) { pc = 0x12007ad3; continue; }
  pc = 0x12007acb; continue;
 }
 0x12007acb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x12007ad3 => {
  { let v: u32 = 0x12050b4cu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007ae0); }
 let mut pc: u32 = 0x12007ae0;
 loop { match pc {
 0x12007ae0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x12007b2d; continue; }
  pc = 0x12007afd; continue;
 }
 0x12007afd => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12007b23; continue; }
  pc = 0x12007b01; continue;
 }
 0x12007b01 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12007b10; continue; }
  pc = 0x12007b07; continue;
 }
 0x12007b07 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12007b0d); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12007b10; continue;
 }
 0x12007b10 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12007b16); f_120344ae(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x12007b23 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x12007b2d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007b40); }
 let mut pc: u32 = 0x12007b40;
 loop { match pc {
 0x12007b40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  if !cpu.zf { pc = 0x12007b69; continue; }
  pc = 0x12007b4e; continue;
 }
 0x12007b4e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12007b56); f_12033f10(cpu);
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
 0x12007b69 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12007bc4; continue; }
  pc = 0x12007b6f; continue;
 }
 0x12007b6f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x12007c04; continue; }
  pc = 0x12007b77; continue;
 }
 0x12007b77 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x12007b7e); f_12033e80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x12007bc4; continue; }
  pc = 0x12007b86; continue;
 }
 0x12007b86 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x12007bc4; continue; }
  pc = 0x12007b8f; continue;
 }
 0x12007b8f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x12007bab; continue; }
  pc = 0x12007b9b; continue;
 }
 0x12007b9b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x12007b9b; continue; }
  pc = 0x12007bab; continue;
 }
 0x12007bab => {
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
 0x12007bc4 => {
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
  cpu.push(0x12007bde); f_12033f10(cpu);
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
  pc = 0x12007c04; continue;
 }
 0x12007c04 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007c10); }
 let mut pc: u32 = 0x12007c10;
 loop { match pc {
 0x12007c10 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x1204bf50u32; cpu.eax = v; }
  { let v: u32 = 0x80u32; cpu.ecx = v; }
  pc = 0x12007c1e; continue;
 }
 0x12007c1e => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); }
  if !cpu.zf { pc = 0x12007c2f; continue; }
  pc = 0x12007c22; continue;
 }
 0x12007c22 => {
  { let v: u32 = 0x3ffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x12007c2f; continue;
 }
 0x12007c2f => {
  { let v: u32 = cpu.add32(cpu.eax, 0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12007c1e; continue; }
  pc = 0x12007c37; continue;
 }
 0x12007c37 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007c40); }
 let mut pc: u32 = 0x12007c40;
 loop { match pc {
 0x12007c40 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x121f4458u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1204bf9cu32; cpu.eax = v; }
  { let v: u32 = 0x80u32; cpu.edx = v; }
  pc = 0x12007c56; continue;
 }
 0x12007c56 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x12007c7b; continue; }
  pc = 0x12007c5d; continue;
 }
 0x12007c5d => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x12007c7b; continue; }
  pc = 0x12007c61; continue;
 }
 0x12007c61 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffbcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x12007c7b; continue; }
  pc = 0x12007c76; continue;
 }
 0x12007c76 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  pc = 0x12007c7b; continue;
 }
 0x12007c7b => {
  { let v: u32 = cpu.add32(cpu.eax, 0x80u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x12007c56; continue; }
  pc = 0x12007c83; continue;
 }
 0x12007c83 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12007c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12007c90); }
 let mut pc: u32 = 0x12007c90;
 loop { match pc {
 0x12007c90 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xe4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xf4u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.rf32(0x524u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x524u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x1a8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x51cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x178u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x520u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx.wrapping_add(0x2a0u32); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12007d18); f_120222d0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x121a3afcu32); cpu.push(0x12007d1f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x121a3b40u32); cpu.push(0x12007d28); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = (cpu.r32(0x58u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0x540u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf32(0x58u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x12007d3f; continue;
 }
 0x12007d3f => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x12041238u32); cpu.set_st(0, v); }
  cpu.push(0x12007d4c); f_120340b0(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x5cu32.wrapping_add(cpu.esp).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, 0x4u32); }
  if (cpu.sf != cpu.of) { pc = 0x12007d3f; continue; }
  pc = 0x12007d59; continue;
 }
 0x12007d59 => {
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4968u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4964u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4960u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12007d8c); f_12004910(cpu);
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x121f4968u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4964u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x121f4960u32); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12007dd3); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12007e32); f_12005e10(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x12007e63; continue; }
  pc = 0x12007e3f; continue;
 }
 0x12007e3f => {
  { let v = cpu.rf32(0x1204116cu32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x12007e63; continue;
 }
 0x12007e63 => {
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x9cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x4u32; cpu.ecx = v; }
  pc = 0x12007e75; continue;
 }
 0x12007e75 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x18u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x12007e75; continue; }
  pc = 0x12007e7d; continue;
 }
 0x12007e7d => {
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x98u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0xb0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xe0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x12007ed8); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12007f19); f_12004910(cpu);
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12007f60); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12007fa1); f_12004910(cpu);
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12007fe0); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12008021); f_12004910(cpu);
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12008062); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120080a6); f_12004910(cpu);
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x74u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x54u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120080ea); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xa0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xbcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xd0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xd4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xc4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xe8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xc0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xd8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x94u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xa8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xf0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0x121a3b10u32); cpu.push(0x120081f2); cpu.call(t);
  { let v = cpu.rf32(0x1a8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x12041108u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x120083ef; continue; }
  pc = 0x1200820c; continue;
 }
 0x1200820c => {
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1200823a); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1200827b); f_12004910(cpu);
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x120082c5); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x6cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x68u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x12008306); f_12004910(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x5cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x1a8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) / cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xa0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xbcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xd0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xd4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xd8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xa8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xf0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0x121a3b10u32); cpu.push(0x120083ec); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x120083ef; continue;
 }
 0x120083ef => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xe4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008400); }
 let mut pc: u32 = 0x12008400;
 loop { match pc {
 0x12008400 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12008411; continue; }
  pc = 0x1200840c; continue;
 }
 0x1200840c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x12008413; continue;
 }
 0x12008411 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x12008413; continue;
 }
 0x12008413 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12008422; continue; }
  pc = 0x1200841d; continue;
 }
 0x1200841d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x12008424; continue;
 }
 0x12008422 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x12008424; continue;
 }
 0x12008424 => {
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12008433); f_12033f10(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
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
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008470); }
 let mut pc: u32 = 0x12008470;
 loop { match pc {
 0x12008470 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120084dd; continue; }
  pc = 0x1200847c; continue;
 }
 0x1200847c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x12008489; continue; }
  pc = 0x12008484; continue;
 }
 0x12008484 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x1200848b; continue;
 }
 0x12008489 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x1200848b; continue;
 }
 0x1200848b => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  cpu.push(0x120084a6); f_12033f10(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x120084dd => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120084f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120084f0); }
 let mut pc: u32 = 0x120084f0;
 loop { match pc {
 0x120084f0 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1200856e; continue; }
  pc = 0x12008508; continue;
 }
 0x12008508 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12008516; continue; }
  pc = 0x12008511; continue;
 }
 0x12008511 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x12008518; continue;
 }
 0x12008516 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x12008518; continue;
 }
 0x12008518 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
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
  cpu.push(0x12008535); f_12033f10(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edi = v; }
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
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1200856e => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008580); }
 let mut pc: u32 = 0x12008580;
 loop { match pc {
 0x12008580 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  { let v: u32 = 0x12044440u32; cpu.esi = v; }
  if !cpu.zf { pc = 0x12008596; continue; }
  pc = 0x12008591; continue;
 }
 0x12008591 => {
  { let v: u32 = 0x12044438u32; cpu.esi = v; }
  pc = 0x12008596; continue;
 }
 0x12008596 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120085fb; continue; }
  pc = 0x1200859a; continue;
 }
 0x1200859a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x120085a7; continue; }
  pc = 0x120085a2; continue;
 }
 0x120085a2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  pc = 0x120085a9; continue;
 }
 0x120085a7 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x120085a9; continue;
 }
 0x120085a9 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  cpu.push(0x120085c4); f_12033f10(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x120085fb => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008610); }
 let mut pc: u32 = 0x12008610;
 loop { match pc {
 0x12008610 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12008624); f_12033ab0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008630); }
 let mut pc: u32 = 0x12008630;
 loop { match pc {
 0x12008630 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12008648); f_12033ab0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008650); }
 let mut pc: u32 = 0x12008650;
 loop { match pc {
 0x12008650 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1200865f); f_12033b20(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008670); }
 let mut pc: u32 = 0x12008670;
 loop { match pc {
 0x12008670 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12008683); f_12033b20(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008690); }
 let mut pc: u32 = 0x12008690;
 loop { match pc {
 0x12008690 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120086a4); f_12033b70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120086b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120086b0); }
 let mut pc: u32 = 0x120086b0;
 loop { match pc {
 0x120086b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x120086c8); f_12033b70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120086d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120086d0); }
 let mut pc: u32 = 0x120086d0;
 loop { match pc {
 0x120086d0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x120086d8); f_12033e80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x120086e2); f_12033a50(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120086f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120086f0); }
 let mut pc: u32 = 0x120086f0;
 loop { match pc {
 0x120086f0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x120086f8); f_12033e80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x12008702); f_12033a80(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008710); }
 let mut pc: u32 = 0x12008710;
 loop { match pc {
 0x12008710 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1200871a); f_12033c00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008720); }
 let mut pc: u32 = 0x12008720;
 loop { match pc {
 0x12008720 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008730); }
 let mut pc: u32 = 0x12008730;
 loop { match pc {
 0x12008730 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x12008768; continue; }
  pc = 0x1200873d; continue;
 }
 0x1200873d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x12008790u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12008752); f_120345fa(cpu);
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x12008760; continue; }
  pc = 0x12008757; continue;
 }
 0x12008757 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1200875d); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x12008760; continue;
 }
 0x12008760 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x12008768 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1200876f); f_12008790(cpu);
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1200877d; continue; }
  pc = 0x12008774; continue;
 }
 0x12008774 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1200877a); f_1202ba70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x1200877d; continue;
 }
 0x1200877d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008790); }
 let mut pc: u32 = 0x12008790;
 loop { match pc {
 0x12008790 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1203f518u32; cpu.push(v); }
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
  if cpu.zf { pc = 0x120087e9; continue; }
  pc = 0x120087bd; continue;
 }
 0x120087bd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x120087e2; continue; }
  pc = 0x120087c6; continue;
 }
 0x120087c6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x120087e2; continue; }
  pc = 0x120087ca; continue;
 }
 0x120087ca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120087d9; continue; }
  pc = 0x120087d0; continue;
 }
 0x120087d0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120087d6); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x120087d9; continue;
 }
 0x120087d9 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x120087df); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x120087e2; continue;
 }
 0x120087e2 => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x120087e9; continue;
 }
 0x120087e9 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x120087f8); f_1202bad0(cpu);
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
pub fn f_12008810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008810); }
 let mut pc: u32 = 0x12008810;
 loop { match pc {
 0x12008810 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  if cpu.zf { pc = 0x12008848; continue; }
  pc = 0x1200881e; continue;
 }
 0x1200881e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v = 0x12007180u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12008832); f_120345fa(cpu);
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x12008840; continue; }
  pc = 0x12008837; continue;
 }
 0x12008837 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1200883d); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x12008840; continue;
 }
 0x12008840 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x12008848 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12008879; continue; }
  pc = 0x1200884e; continue;
 }
 0x1200884e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x12008873; continue; }
  pc = 0x12008857; continue;
 }
 0x12008857 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x12008873; continue; }
  pc = 0x1200885b; continue;
 }
 0x1200885b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1200886a; continue; }
  pc = 0x12008861; continue;
 }
 0x12008861 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12008867); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1200886a; continue;
 }
 0x1200886a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12008870); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12008873; continue;
 }
 0x12008873 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x12008879; continue;
 }
 0x12008879 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x12008887; continue; }
  pc = 0x1200887e; continue;
 }
 0x1200887e => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x12008884); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x12008887; continue;
 }
 0x12008887 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008890); }
 let mut pc: u32 = 0x12008890;
 loop { match pc {
 0x12008890 => {
  cpu.push(0x12008895); f_120088a0(cpu);
  pc = 0x120088c0; continue;
 }
 0x120088c0 => {
  { let v = 0x120088d0u32; cpu.push(v); }
  cpu.push(0x120088ca); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120088a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120088a0); }
 let mut pc: u32 = 0x120088a0;
 loop { match pc {
 0x120088a0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12160eb8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12160ebcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12160ec0u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120088d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120088d0); }
 let mut pc: u32 = 0x120088d0;
 loop { match pc {
 0x120088d0 => {
  { let v: u32 = cpu.r32(0x12160eb8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x120088e2; continue; }
  pc = 0x120088d9; continue;
 }
 0x120088d9 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x120088df); f_120344ae(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x120088e2; continue;
 }
 0x120088e2 => {
  { let v: u32 = 0x0u32; cpu.w32(0x12160eb8u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x12160ebcu32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x12160ec0u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008910); }
 let mut pc: u32 = 0x12008910;
 loop { match pc {
 0x12008910 => {
  pc = 0x12008920; continue;
 }
 0x12008920 => {
  { let v: u32 = 0x120447bcu32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x12008947; continue; }
  pc = 0x12008929; continue;
 }
 0x12008929 => {
  { let v = 0x12050e28u32; cpu.push(v); }
  { let v = 0x12050e24u32; cpu.push(v); }
  { let v = 0x12050e20u32; cpu.push(v); }
  { let v = 0x120447b0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12008943); f_12034770(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x12008947 => {
  { let v: u32 = 0x0u32; cpu.w32(0x12050e20u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x12050e24u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x12050e28u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008970); }
 let mut pc: u32 = 0x12008970;
 loop { match pc {
 0x12008970 => {
  pc = 0x12008980; continue;
 }
 0x12008980 => {
  { let v: u32 = 0x0u32; cpu.w32(0x121618b0u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x121618b4u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x121618b8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120089a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120089a0); }
 let mut pc: u32 = 0x120089a0;
 loop { match pc {
 0x120089a0 => {
  cpu.push(0x120089a5); f_120089b0(cpu);
  pc = 0x120089c0; continue;
 }
 0x120089c0 => {
  { let v = 0x120089d0u32; cpu.push(v); }
  cpu.push(0x120089ca); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120089b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120089b0); }
 let mut pc: u32 = 0x120089b0;
 loop { match pc {
 0x120089b0 => {
  { let v: u32 = 0x12051d40u32; cpu.ecx = v; }
  f_1200b620(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120089d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120089d0); }
 let mut pc: u32 = 0x120089d0;
 loop { match pc {
 0x120089d0 => {
  { let v: u32 = 0x12051d40u32; cpu.ecx = v; }
  f_120089e0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120089e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120089e0); }
 let mut pc: u32 = 0x120089e0;
 loop { match pc {
 0x120089e0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1203f642u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x10eae0u32.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x408u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x12008a29; continue; }
  pc = 0x12008a20; continue;
 }
 0x12008a20 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12008a26); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12008a29; continue;
 }
 0x12008a29 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x408u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x40cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x410u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x4u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008a47); f_1202bad0(cpu);
  { let v: u32 = cpu.r32(0x10eaccu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x12008a5f; continue; }
  pc = 0x12008a56; continue;
 }
 0x12008a56 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12008a5c); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12008a5f; continue;
 }
 0x12008a5f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1200ed10u32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v: u32 = 0xac8u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = 0x438u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10eaccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10ead0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10ead4u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = 0x2u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008a92); f_120345fa(cpu);
  { let v: u32 = 0x68cu32.wrapping_add(cpu.edi); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u8 = 0x7u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x12008ad6; continue; }
  pc = 0x12008aab; continue;
 }
 0x12008aab => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x12008ad0; continue; }
  pc = 0x12008ab4; continue;
 }
 0x12008ab4 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x12008ad0; continue; }
  pc = 0x12008ab8; continue;
 }
 0x12008ab8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x12008ac7; continue; }
  pc = 0x12008abe; continue;
 }
 0x12008abe => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12008ac4); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12008ac7; continue;
 }
 0x12008ac7 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x12008acd); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12008ad0; continue;
 }
 0x12008ad0 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x124u32.wrapping_add(cpu.ebp), v); }
  pc = 0x12008ad6; continue;
 }
 0x12008ad6 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x104u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0xcu8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008aed); f_12007180(cpu);
  { let v: u32 = 0x100u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0xbu8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008afd); f_12007180(cpu);
  { let v: u32 = 0xfcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0xau8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008b0d); f_12007180(cpu);
  { let v: u32 = 0xf8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0x9u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008b1d); f_12007180(cpu);
  { let v: u32 = 0xa4u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0x8u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008b2d); f_12007180(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008b39); f_1202bad0(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008b45); f_1202bad0(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x648u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x14u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  if cpu.zf { pc = 0x12008b67; continue; }
  pc = 0x12008b5c; continue;
 }
 0x12008b5c => {
  cpu.push(0x12008b61); f_1200a670(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x648u32.wrapping_add(cpu.esi), v); }
  pc = 0x12008b67; continue;
 }
 0x12008b67 => {
  { let v: u32 = cpu.r32(0x644u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x13u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008b81; continue; }
  pc = 0x12008b76; continue;
 }
 0x12008b76 => {
  cpu.push(0x12008b7b); f_1200a670(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x644u32.wrapping_add(cpu.esi), v); }
  pc = 0x12008b81; continue;
 }
 0x12008b81 => {
  { let v: u32 = cpu.r32(0x630u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x12u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008b9b; continue; }
  pc = 0x12008b90; continue;
 }
 0x12008b90 => {
  cpu.push(0x12008b95); f_1200a670(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x630u32.wrapping_add(cpu.esi), v); }
  pc = 0x12008b9b; continue;
 }
 0x12008b9b => {
  { let v: u32 = cpu.r32(0x62cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x11u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008bb5; continue; }
  pc = 0x12008baa; continue;
 }
 0x12008baa => {
  cpu.push(0x12008baf); f_1200a670(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x62cu32.wrapping_add(cpu.esi), v); }
  pc = 0x12008bb5; continue;
 }
 0x12008bb5 => {
  { let v: u32 = cpu.r32(0x628u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x10u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008bcf; continue; }
  pc = 0x12008bc4; continue;
 }
 0x12008bc4 => {
  cpu.push(0x12008bc9); f_1200a670(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x628u32.wrapping_add(cpu.esi), v); }
  pc = 0x12008bcf; continue;
 }
 0x12008bcf => {
  { let v: u32 = 0x430u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0xfu8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008bdf); f_1200e510(cpu);
  { let v: u32 = 0x424u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0xeu8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008bef); f_1201ec00(cpu);
  { let v: u32 = 0x418u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u8 = 0xdu8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008bff); f_1201ec00(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008c0a); f_12008e20(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008c19); f_12031100(cpu);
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
pub fn f_12008c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008c30); }
 let mut pc: u32 = 0x12008c30;
 loop { match pc {
 0x12008c30 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1203f702u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x648u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = 0x7u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x12008c7e; continue; }
  pc = 0x12008c64; continue;
 }
 0x12008c64 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x12008c78; continue; }
  pc = 0x12008c6d; continue;
 }
 0x12008c6d => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008c78; continue; }
  pc = 0x12008c71; continue;
 }
 0x12008c71 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12008c78); f_1200a700(cpu);
  pc = 0x12008c78; continue;
 }
 0x12008c78 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x648u32.wrapping_add(cpu.esi), v); }
  pc = 0x12008c7e; continue;
 }
 0x12008c7e => {
  { let v: u32 = cpu.r32(0x644u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008ca7; continue; }
  pc = 0x12008c8d; continue;
 }
 0x12008c8d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x12008ca1; continue; }
  pc = 0x12008c96; continue;
 }
 0x12008c96 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008ca1; continue; }
  pc = 0x12008c9a; continue;
 }
 0x12008c9a => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12008ca1); f_1200a700(cpu);
  pc = 0x12008ca1; continue;
 }
 0x12008ca1 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x644u32.wrapping_add(cpu.esi), v); }
  pc = 0x12008ca7; continue;
 }
 0x12008ca7 => {
  { let v: u32 = cpu.r32(0x630u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008cd0; continue; }
  pc = 0x12008cb6; continue;
 }
 0x12008cb6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x12008cca; continue; }
  pc = 0x12008cbf; continue;
 }
 0x12008cbf => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008cca; continue; }
  pc = 0x12008cc3; continue;
 }
 0x12008cc3 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12008cca); f_1200a700(cpu);
  pc = 0x12008cca; continue;
 }
 0x12008cca => {
  { let v: u32 = cpu.ebx; cpu.w32(0x630u32.wrapping_add(cpu.esi), v); }
  pc = 0x12008cd0; continue;
 }
 0x12008cd0 => {
  { let v: u32 = cpu.r32(0x62cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008cf9; continue; }
  pc = 0x12008cdf; continue;
 }
 0x12008cdf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x12008cf3; continue; }
  pc = 0x12008ce8; continue;
 }
 0x12008ce8 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008cf3; continue; }
  pc = 0x12008cec; continue;
 }
 0x12008cec => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12008cf3); f_1200a700(cpu);
  pc = 0x12008cf3; continue;
 }
 0x12008cf3 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x62cu32.wrapping_add(cpu.esi), v); }
  pc = 0x12008cf9; continue;
 }
 0x12008cf9 => {
  { let v: u32 = cpu.r32(0x628u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008d22; continue; }
  pc = 0x12008d08; continue;
 }
 0x12008d08 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x12008d1c; continue; }
  pc = 0x12008d11; continue;
 }
 0x12008d11 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008d1c; continue; }
  pc = 0x12008d15; continue;
 }
 0x12008d15 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x12008d1c); f_1200a700(cpu);
  pc = 0x12008d1c; continue;
 }
 0x12008d1c => {
  { let v: u32 = cpu.ebx; cpu.w32(0x628u32.wrapping_add(cpu.esi), v); }
  pc = 0x12008d22; continue;
 }
 0x12008d22 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x430u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x104u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u8 = 0xcu8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x12008d47; continue; }
  pc = 0x12008d3c; continue;
 }
 0x12008d3c => {
  cpu.push(0x12008d41); f_1200a670(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x104u32.wrapping_add(cpu.edi), v); }
  pc = 0x12008d47; continue;
 }
 0x12008d47 => {
  { let v: u32 = 0x100u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u8 = 0xbu8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008d57); f_12007180(cpu);
  { let v: u32 = 0xfcu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u8 = 0xau8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008d67); f_12007180(cpu);
  { let v: u32 = 0xf8u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u8 = 0x9u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008d77); f_12007180(cpu);
  { let v: u32 = 0xa4u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u8 = 0x8u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008d87); f_12007180(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008d93); f_1202bad0(cpu);
  { let v: u32 = cpu.r32(0x424u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x12008daa; continue; }
  pc = 0x12008da3; continue;
 }
 0x12008da3 => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x12008daa); f_12008810(cpu);
  pc = 0x12008daa; continue;
 }
 0x12008daa => {
  { let v: u32 = cpu.ebx; cpu.w32(0x424u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x428u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x42cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x418u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x12008dd1; continue; }
  pc = 0x12008dca; continue;
 }
 0x12008dca => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x12008dd1); f_12008810(cpu);
  pc = 0x12008dd1; continue;
 }
 0x12008dd1 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x418u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x41cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x420u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x408u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0xdu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008df6); f_1201edb0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008e05); f_1202bad0(cpu);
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
pub fn f_12008e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008e20); }
 let mut pc: u32 = 0x12008e20;
 loop { match pc {
 0x12008e20 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1203f718u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x408u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x12008e57; continue; }
  pc = 0x12008e4e; continue;
 }
 0x12008e4e => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x12008e54); f_120344ae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x12008e57; continue;
 }
 0x12008e57 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x408u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x40cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x410u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x12008e78); f_1202bad0(cpu);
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
pub fn f_12008e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008e90); }
 let mut pc: u32 = 0x12008e90;
 loop { match pc {
 0x12008e90 => {
  cpu.push(0x12008e95); f_12008ea0(cpu);
  pc = 0x12008ec0; continue;
 }
 0x12008ec0 => {
  { let v = 0x12008ed0u32; cpu.push(v); }
  cpu.push(0x12008eca); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008ea0); }
 let mut pc: u32 = 0x12008ea0;
 loop { match pc {
 0x12008ea0 => {
  { let v = 0x120447c8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120447c4u32; cpu.push(v); }
  { let v: u32 = 0x12161590u32; cpu.ecx = v; }
  cpu.push(0x12008eba); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008ed0); }
 let mut pc: u32 = 0x12008ed0;
 loop { match pc {
 0x12008ed0 => {
  { let v: u32 = 0x12161590u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008ee0); }
 let mut pc: u32 = 0x12008ee0;
 loop { match pc {
 0x12008ee0 => {
  cpu.push(0x12008ee5); f_12008ef0(cpu);
  pc = 0x12008f10; continue;
 }
 0x12008f10 => {
  { let v = 0x12008f20u32; cpu.push(v); }
  cpu.push(0x12008f1a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008ef0); }
 let mut pc: u32 = 0x12008ef0;
 loop { match pc {
 0x12008ef0 => {
  { let v = 0x120447fcu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120447f8u32; cpu.push(v); }
  { let v: u32 = 0x121610f8u32; cpu.ecx = v; }
  cpu.push(0x12008f0a); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008f20); }
 let mut pc: u32 = 0x12008f20;
 loop { match pc {
 0x12008f20 => {
  { let v: u32 = 0x121610f8u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008f30); }
 let mut pc: u32 = 0x12008f30;
 loop { match pc {
 0x12008f30 => {
  cpu.push(0x12008f35); f_12008f40(cpu);
  pc = 0x12008f60; continue;
 }
 0x12008f60 => {
  { let v = 0x12008f70u32; cpu.push(v); }
  cpu.push(0x12008f6a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008f40); }
 let mut pc: u32 = 0x12008f40;
 loop { match pc {
 0x12008f40 => {
  { let v = 0x12044830u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044824u32; cpu.push(v); }
  { let v: u32 = 0x12051a68u32; cpu.ecx = v; }
  cpu.push(0x12008f5a); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008f70); }
 let mut pc: u32 = 0x12008f70;
 loop { match pc {
 0x12008f70 => {
  { let v: u32 = 0x12051a68u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008f80); }
 let mut pc: u32 = 0x12008f80;
 loop { match pc {
 0x12008f80 => {
  cpu.push(0x12008f85); f_12008f90(cpu);
  pc = 0x12008fc0; continue;
 }
 0x12008fc0 => {
  { let v = 0x12008fd0u32; cpu.push(v); }
  cpu.push(0x12008fca); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008f90); }
 let mut pc: u32 = 0x12008f90;
 loop { match pc {
 0x12008f90 => {
  { let v = 0x12044888u32; cpu.push(v); }
  { let v = 0x12044880u32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044880u32; cpu.push(v); }
  { let v: u32 = 0x12050d70u32; cpu.ecx = v; }
  cpu.push(0x12008fb0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008fd0); }
 let mut pc: u32 = 0x12008fd0;
 loop { match pc {
 0x12008fd0 => {
  { let v: u32 = 0x12050d70u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008fe0); }
 let mut pc: u32 = 0x12008fe0;
 loop { match pc {
 0x12008fe0 => {
  cpu.push(0x12008fe5); f_12008ff0(cpu);
  pc = 0x12009010; continue;
 }
 0x12009010 => {
  { let v = 0x12009020u32; cpu.push(v); }
  cpu.push(0x1200901a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12008ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12008ff0); }
 let mut pc: u32 = 0x12008ff0;
 loop { match pc {
 0x12008ff0 => {
  { let v = 0x120448bcu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120448b0u32; cpu.push(v); }
  { let v: u32 = 0x12051150u32; cpu.ecx = v; }
  cpu.push(0x1200900a); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009020); }
 let mut pc: u32 = 0x12009020;
 loop { match pc {
 0x12009020 => {
  { let v: u32 = 0x12051150u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009030); }
 let mut pc: u32 = 0x12009030;
 loop { match pc {
 0x12009030 => {
  cpu.push(0x12009035); f_12009040(cpu);
  pc = 0x12009070; continue;
 }
 0x12009070 => {
  { let v = 0x12009080u32; cpu.push(v); }
  cpu.push(0x1200907a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009040); }
 let mut pc: u32 = 0x12009040;
 loop { match pc {
 0x12009040 => {
  { let v = 0x12044910u32; cpu.push(v); }
  { let v = 0x12044908u32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120448f8u32; cpu.push(v); }
  { let v: u32 = 0x12161910u32; cpu.ecx = v; }
  cpu.push(0x12009060); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009080); }
 let mut pc: u32 = 0x12009080;
 loop { match pc {
 0x12009080 => {
  { let v: u32 = 0x12161910u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009090); }
 let mut pc: u32 = 0x12009090;
 loop { match pc {
 0x12009090 => {
  cpu.push(0x12009095); f_120090a0(cpu);
  pc = 0x120090d0; continue;
 }
 0x120090d0 => {
  { let v = 0x120090e0u32; cpu.push(v); }
  cpu.push(0x120090da); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120090a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120090a0); }
 let mut pc: u32 = 0x120090a0;
 loop { match pc {
 0x120090a0 => {
  { let v = 0x120449b0u32; cpu.push(v); }
  { let v = 0x120449a0u32; cpu.push(v); }
  { let v = 0x1204499cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044990u32; cpu.push(v); }
  { let v: u32 = 0x12160e18u32; cpu.ecx = v; }
  cpu.push(0x120090c0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120090e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120090e0); }
 let mut pc: u32 = 0x120090e0;
 loop { match pc {
 0x120090e0 => {
  { let v: u32 = 0x12160e18u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120090f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120090f0); }
 let mut pc: u32 = 0x120090f0;
 loop { match pc {
 0x120090f0 => {
  cpu.push(0x120090f5); f_12009100(cpu);
  pc = 0x12009130; continue;
 }
 0x12009130 => {
  { let v = 0x12009140u32; cpu.push(v); }
  cpu.push(0x1200913a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009100); }
 let mut pc: u32 = 0x12009100;
 loop { match pc {
 0x12009100 => {
  { let v = 0x12044a40u32; cpu.push(v); }
  { let v = 0x12044a38u32; cpu.push(v); }
  { let v = 0x12044a34u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044a24u32; cpu.push(v); }
  { let v: u32 = 0x12050dc8u32; cpu.ecx = v; }
  cpu.push(0x12009120); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009140); }
 let mut pc: u32 = 0x12009140;
 loop { match pc {
 0x12009140 => {
  { let v: u32 = 0x12050dc8u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009150); }
 let mut pc: u32 = 0x12009150;
 loop { match pc {
 0x12009150 => {
  cpu.push(0x12009155); f_12009160(cpu);
  pc = 0x12009190; continue;
 }
 0x12009190 => {
  { let v = 0x120091a0u32; cpu.push(v); }
  cpu.push(0x1200919a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009160); }
 let mut pc: u32 = 0x12009160;
 loop { match pc {
 0x12009160 => {
  { let v = 0x12044a80u32; cpu.push(v); }
  { let v = 0x12044a78u32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044a78u32; cpu.push(v); }
  { let v: u32 = 0x12050cf0u32; cpu.ecx = v; }
  cpu.push(0x12009180); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120091a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120091a0); }
 let mut pc: u32 = 0x120091a0;
 loop { match pc {
 0x120091a0 => {
  { let v: u32 = 0x12050cf0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120091b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120091b0); }
 let mut pc: u32 = 0x120091b0;
 loop { match pc {
 0x120091b0 => {
  cpu.push(0x120091b5); f_120091c0(cpu);
  pc = 0x120091e0; continue;
 }
 0x120091e0 => {
  { let v = 0x120091f0u32; cpu.push(v); }
  cpu.push(0x120091ea); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120091c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120091c0); }
 let mut pc: u32 = 0x120091c0;
 loop { match pc {
 0x120091c0 => {
  { let v = 0x12044ab4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044aa8u32; cpu.push(v); }
  { let v: u32 = 0x12051380u32; cpu.ecx = v; }
  cpu.push(0x120091da); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120091f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120091f0); }
 let mut pc: u32 = 0x120091f0;
 loop { match pc {
 0x120091f0 => {
  { let v: u32 = 0x12051380u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009200); }
 let mut pc: u32 = 0x12009200;
 loop { match pc {
 0x12009200 => {
  cpu.push(0x12009205); f_12009210(cpu);
  pc = 0x12009240; continue;
 }
 0x12009240 => {
  { let v = 0x12009250u32; cpu.push(v); }
  cpu.push(0x1200924a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009210); }
 let mut pc: u32 = 0x12009210;
 loop { match pc {
 0x12009210 => {
  { let v = 0x12044afcu32; cpu.push(v); }
  { let v = 0x12044af0u32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044af0u32; cpu.push(v); }
  { let v: u32 = 0x121613d0u32; cpu.ecx = v; }
  cpu.push(0x12009230); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009250); }
 let mut pc: u32 = 0x12009250;
 loop { match pc {
 0x12009250 => {
  { let v: u32 = 0x121613d0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009260); }
 let mut pc: u32 = 0x12009260;
 loop { match pc {
 0x12009260 => {
  cpu.push(0x12009265); f_12009270(cpu);
  pc = 0x120092a0; continue;
 }
 0x120092a0 => {
  { let v = 0x120092b0u32; cpu.push(v); }
  cpu.push(0x120092aa); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009270); }
 let mut pc: u32 = 0x12009270;
 loop { match pc {
 0x12009270 => {
  { let v = 0x12044b38u32; cpu.push(v); }
  { let v = 0x12044b2cu32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044b2cu32; cpu.push(v); }
  { let v: u32 = 0x121614a0u32; cpu.ecx = v; }
  cpu.push(0x12009290); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120092b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120092b0); }
 let mut pc: u32 = 0x120092b0;
 loop { match pc {
 0x120092b0 => {
  { let v: u32 = 0x121614a0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120092c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120092c0); }
 let mut pc: u32 = 0x120092c0;
 loop { match pc {
 0x120092c0 => {
  cpu.push(0x120092c5); f_120092d0(cpu);
  pc = 0x12009300; continue;
 }
 0x12009300 => {
  { let v = 0x12009310u32; cpu.push(v); }
  cpu.push(0x1200930a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120092d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120092d0); }
 let mut pc: u32 = 0x120092d0;
 loop { match pc {
 0x120092d0 => {
  { let v = 0x12044bbcu32; cpu.push(v); }
  { let v = 0x12044b78u32; cpu.push(v); }
  { let v = 0x12044b70u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044b68u32; cpu.push(v); }
  { let v: u32 = 0x121615e0u32; cpu.ecx = v; }
  cpu.push(0x120092f0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009310); }
 let mut pc: u32 = 0x12009310;
 loop { match pc {
 0x12009310 => {
  { let v: u32 = 0x121615e0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009320); }
 let mut pc: u32 = 0x12009320;
 loop { match pc {
 0x12009320 => {
  cpu.push(0x12009325); f_12009330(cpu);
  pc = 0x12009360; continue;
 }
 0x12009360 => {
  { let v = 0x12009370u32; cpu.push(v); }
  cpu.push(0x1200936a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009330); }
 let mut pc: u32 = 0x12009330;
 loop { match pc {
 0x12009330 => {
  { let v = 0x12044c34u32; cpu.push(v); }
  { let v = 0x12044c2cu32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044c2cu32; cpu.push(v); }
  { let v: u32 = 0x12050fc0u32; cpu.ecx = v; }
  cpu.push(0x12009350); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009370); }
 let mut pc: u32 = 0x12009370;
 loop { match pc {
 0x12009370 => {
  { let v: u32 = 0x12050fc0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009380); }
 let mut pc: u32 = 0x12009380;
 loop { match pc {
 0x12009380 => {
  cpu.push(0x12009385); f_12009390(cpu);
  pc = 0x120093c0; continue;
 }
 0x120093c0 => {
  { let v = 0x120093d0u32; cpu.push(v); }
  cpu.push(0x120093ca); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009390); }
 let mut pc: u32 = 0x12009390;
 loop { match pc {
 0x12009390 => {
  { let v = 0x12044c90u32; cpu.push(v); }
  { let v = 0x12044c78u32; cpu.push(v); }
  { let v = 0x12044c70u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044c68u32; cpu.push(v); }
  { let v: u32 = 0x120516a0u32; cpu.ecx = v; }
  cpu.push(0x120093b0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120093d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120093d0); }
 let mut pc: u32 = 0x120093d0;
 loop { match pc {
 0x120093d0 => {
  { let v: u32 = 0x120516a0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120093e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120093e0); }
 let mut pc: u32 = 0x120093e0;
 loop { match pc {
 0x120093e0 => {
  cpu.push(0x120093e5); f_120093f0(cpu);
  pc = 0x12009420; continue;
 }
 0x12009420 => {
  { let v = 0x12009430u32; cpu.push(v); }
  cpu.push(0x1200942a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120093f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120093f0); }
 let mut pc: u32 = 0x120093f0;
 loop { match pc {
 0x120093f0 => {
  { let v = 0x12044ce0u32; cpu.push(v); }
  { let v = 0x12044cd0u32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044cc4u32; cpu.push(v); }
  { let v: u32 = 0x12161be8u32; cpu.ecx = v; }
  cpu.push(0x12009410); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009430(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009430); }
 let mut pc: u32 = 0x12009430;
 loop { match pc {
 0x12009430 => {
  { let v: u32 = 0x12161be8u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009440); }
 let mut pc: u32 = 0x12009440;
 loop { match pc {
 0x12009440 => {
  cpu.push(0x12009445); f_12009450(cpu);
  pc = 0x12009480; continue;
 }
 0x12009480 => {
  { let v = 0x12009490u32; cpu.push(v); }
  cpu.push(0x1200948a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009450); }
 let mut pc: u32 = 0x12009450;
 loop { match pc {
 0x12009450 => {
  { let v = 0x12044d3cu32; cpu.push(v); }
  { let v = 0x12044d24u32; cpu.push(v); }
  { let v = 0x12044d20u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044d14u32; cpu.push(v); }
  { let v: u32 = 0x120510b0u32; cpu.ecx = v; }
  cpu.push(0x12009470); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009490); }
 let mut pc: u32 = 0x12009490;
 loop { match pc {
 0x12009490 => {
  { let v: u32 = 0x120510b0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120094a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120094a0); }
 let mut pc: u32 = 0x120094a0;
 loop { match pc {
 0x120094a0 => {
  cpu.push(0x120094a5); f_120094b0(cpu);
  pc = 0x120094e0; continue;
 }
 0x120094e0 => {
  { let v = 0x120094f0u32; cpu.push(v); }
  cpu.push(0x120094ea); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120094b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120094b0); }
 let mut pc: u32 = 0x120094b0;
 loop { match pc {
 0x120094b0 => {
  { let v = 0x12044dc4u32; cpu.push(v); }
  { let v = 0x12044d80u32; cpu.push(v); }
  { let v = 0x12044d78u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044d70u32; cpu.push(v); }
  { let v: u32 = 0x121616d0u32; cpu.ecx = v; }
  cpu.push(0x120094d0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120094f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120094f0); }
 let mut pc: u32 = 0x120094f0;
 loop { match pc {
 0x120094f0 => {
  { let v: u32 = 0x121616d0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009500); }
 let mut pc: u32 = 0x12009500;
 loop { match pc {
 0x12009500 => {
  cpu.push(0x12009505); f_12009510(cpu);
  pc = 0x12009540; continue;
 }
 0x12009540 => {
  { let v = 0x12009550u32; cpu.push(v); }
  cpu.push(0x1200954a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009510); }
 let mut pc: u32 = 0x12009510;
 loop { match pc {
 0x12009510 => {
  { let v = 0x12044f90u32; cpu.push(v); }
  { let v = 0x12044f40u32; cpu.push(v); }
  { let v = 0x12044d78u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044f34u32; cpu.push(v); }
  { let v: u32 = 0x12160f18u32; cpu.ecx = v; }
  cpu.push(0x12009530); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009550); }
 let mut pc: u32 = 0x12009550;
 loop { match pc {
 0x12009550 => {
  { let v: u32 = 0x12160f18u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009560); }
 let mut pc: u32 = 0x12009560;
 loop { match pc {
 0x12009560 => {
  cpu.push(0x12009565); f_12009570(cpu);
  pc = 0x120095a0; continue;
 }
 0x120095a0 => {
  { let v = 0x120095b0u32; cpu.push(v); }
  cpu.push(0x120095aa); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009570); }
 let mut pc: u32 = 0x12009570;
 loop { match pc {
 0x12009570 => {
  { let v = 0x12045118u32; cpu.push(v); }
  { let v = 0x12045108u32; cpu.push(v); }
  { let v = 0x12044d20u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045100u32; cpu.push(v); }
  { let v: u32 = 0x12161810u32; cpu.ecx = v; }
  cpu.push(0x12009590); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120095b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120095b0); }
 let mut pc: u32 = 0x120095b0;
 loop { match pc {
 0x120095b0 => {
  { let v: u32 = 0x12161810u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120095c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120095c0); }
 let mut pc: u32 = 0x120095c0;
 loop { match pc {
 0x120095c0 => {
  cpu.push(0x120095c5); f_120095d0(cpu);
  pc = 0x12009600; continue;
 }
 0x12009600 => {
  { let v = 0x12009610u32; cpu.push(v); }
  cpu.push(0x1200960a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120095d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120095d0); }
 let mut pc: u32 = 0x120095d0;
 loop { match pc {
 0x120095d0 => {
  { let v = 0x12045188u32; cpu.push(v); }
  { let v = 0x12045180u32; cpu.push(v); }
  { let v = 0x1204517cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045180u32; cpu.push(v); }
  { let v: u32 = 0x12051060u32; cpu.ecx = v; }
  cpu.push(0x120095f0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009610); }
 let mut pc: u32 = 0x12009610;
 loop { match pc {
 0x12009610 => {
  { let v: u32 = 0x12051060u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009620); }
 let mut pc: u32 = 0x12009620;
 loop { match pc {
 0x12009620 => {
  cpu.push(0x12009625); f_12009630(cpu);
  pc = 0x12009660; continue;
 }
 0x12009660 => {
  { let v = 0x12009670u32; cpu.push(v); }
  cpu.push(0x1200966a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009630); }
 let mut pc: u32 = 0x12009630;
 loop { match pc {
 0x12009630 => {
  { let v = 0x1204522cu32; cpu.push(v); }
  { let v = 0x12045180u32; cpu.push(v); }
  { let v = 0x1204517cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045220u32; cpu.push(v); }
  { let v: u32 = 0x120511a0u32; cpu.ecx = v; }
  cpu.push(0x12009650); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009670); }
 let mut pc: u32 = 0x12009670;
 loop { match pc {
 0x12009670 => {
  { let v: u32 = 0x120511a0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009680); }
 let mut pc: u32 = 0x12009680;
 loop { match pc {
 0x12009680 => {
  cpu.push(0x12009685); f_12009690(cpu);
  pc = 0x120096b0; continue;
 }
 0x120096b0 => {
  { let v = 0x120096c0u32; cpu.push(v); }
  cpu.push(0x120096ba); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009690); }
 let mut pc: u32 = 0x12009690;
 loop { match pc {
 0x12009690 => {
  { let v = 0x1204525cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045254u32; cpu.push(v); }
  { let v: u32 = 0x121611a0u32; cpu.ecx = v; }
  cpu.push(0x120096aa); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120096c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120096c0); }
 let mut pc: u32 = 0x120096c0;
 loop { match pc {
 0x120096c0 => {
  { let v: u32 = 0x121611a0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120096d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120096d0); }
 let mut pc: u32 = 0x120096d0;
 loop { match pc {
 0x120096d0 => {
  cpu.push(0x120096d5); f_120096e0(cpu);
  pc = 0x12009710; continue;
 }
 0x12009710 => {
  { let v = 0x12009720u32; cpu.push(v); }
  cpu.push(0x1200971a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120096e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120096e0); }
 let mut pc: u32 = 0x120096e0;
 loop { match pc {
 0x120096e0 => {
  { let v = 0x120452a0u32; cpu.push(v); }
  { let v = 0x12045298u32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1204528cu32; cpu.push(v); }
  { let v: u32 = 0x12051bb0u32; cpu.ecx = v; }
  cpu.push(0x12009700); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009720); }
 let mut pc: u32 = 0x12009720;
 loop { match pc {
 0x12009720 => {
  { let v: u32 = 0x12051bb0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009730); }
 let mut pc: u32 = 0x12009730;
 loop { match pc {
 0x12009730 => {
  cpu.push(0x12009735); f_12009740(cpu);
  pc = 0x12009770; continue;
 }
 0x12009770 => {
  { let v = 0x12009780u32; cpu.push(v); }
  cpu.push(0x1200977a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009740); }
 let mut pc: u32 = 0x12009740;
 loop { match pc {
 0x12009740 => {
  { let v = 0x120452d0u32; cpu.push(v); }
  { let v = 0x12045298u32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120452c8u32; cpu.push(v); }
  { let v: u32 = 0x12160cd8u32; cpu.ecx = v; }
  cpu.push(0x12009760); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009780); }
 let mut pc: u32 = 0x12009780;
 loop { match pc {
 0x12009780 => {
  { let v: u32 = 0x12160cd8u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009790); }
 let mut pc: u32 = 0x12009790;
 loop { match pc {
 0x12009790 => {
  cpu.push(0x12009795); f_120097a0(cpu);
  pc = 0x120097d0; continue;
 }
 0x120097d0 => {
  { let v = 0x120097e0u32; cpu.push(v); }
  cpu.push(0x120097da); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120097a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120097a0); }
 let mut pc: u32 = 0x120097a0;
 loop { match pc {
 0x120097a0 => {
  { let v = 0x12045344u32; cpu.push(v); }
  { let v = 0x12045318u32; cpu.push(v); }
  { let v = 0x12045310u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045308u32; cpu.push(v); }
  { let v: u32 = 0x12161680u32; cpu.ecx = v; }
  cpu.push(0x120097c0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120097e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120097e0); }
 let mut pc: u32 = 0x120097e0;
 loop { match pc {
 0x120097e0 => {
  { let v: u32 = 0x12161680u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120097f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120097f0); }
 let mut pc: u32 = 0x120097f0;
 loop { match pc {
 0x120097f0 => {
  cpu.push(0x120097f5); f_12009800(cpu);
  pc = 0x12009830; continue;
 }
 0x12009830 => {
  { let v = 0x12009840u32; cpu.push(v); }
  cpu.push(0x1200983a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009800); }
 let mut pc: u32 = 0x12009800;
 loop { match pc {
 0x12009800 => {
  { let v = 0x120453acu32; cpu.push(v); }
  { let v = 0x12045390u32; cpu.push(v); }
  { let v = 0x12045388u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045380u32; cpu.push(v); }
  { let v: u32 = 0x12161720u32; cpu.ecx = v; }
  cpu.push(0x12009820); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009840); }
 let mut pc: u32 = 0x12009840;
 loop { match pc {
 0x12009840 => {
  { let v: u32 = 0x12161720u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009850); }
 let mut pc: u32 = 0x12009850;
 loop { match pc {
 0x12009850 => {
  cpu.push(0x12009855); f_12009860(cpu);
  pc = 0x12009890; continue;
 }
 0x12009890 => {
  { let v = 0x120098a0u32; cpu.push(v); }
  cpu.push(0x1200989a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009860); }
 let mut pc: u32 = 0x12009860;
 loop { match pc {
 0x12009860 => {
  { let v = 0x120453f4u32; cpu.push(v); }
  { let v = 0x120453ecu32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120453e0u32; cpu.push(v); }
  { let v: u32 = 0x12161380u32; cpu.ecx = v; }
  cpu.push(0x12009880); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120098a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120098a0); }
 let mut pc: u32 = 0x120098a0;
 loop { match pc {
 0x120098a0 => {
  { let v: u32 = 0x12161380u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120098b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120098b0); }
 let mut pc: u32 = 0x120098b0;
 loop { match pc {
 0x120098b0 => {
  cpu.push(0x120098b5); f_120098c0(cpu);
  pc = 0x120098f0; continue;
 }
 0x120098f0 => {
  { let v = 0x12009900u32; cpu.push(v); }
  cpu.push(0x120098fa); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120098c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120098c0); }
 let mut pc: u32 = 0x120098c0;
 loop { match pc {
 0x120098c0 => {
  { let v = 0x120454d0u32; cpu.push(v); }
  { let v = 0x12045484u32; cpu.push(v); }
  { let v = 0x12044d78u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1204547cu32; cpu.push(v); }
  { let v: u32 = 0x12050ba0u32; cpu.ecx = v; }
  cpu.push(0x120098e0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009900); }
 let mut pc: u32 = 0x12009900;
 loop { match pc {
 0x12009900 => {
  { let v: u32 = 0x12050ba0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009910); }
 let mut pc: u32 = 0x12009910;
 loop { match pc {
 0x12009910 => {
  cpu.push(0x12009915); f_12009920(cpu);
  pc = 0x12009950; continue;
 }
 0x12009950 => {
  { let v = 0x12009960u32; cpu.push(v); }
  cpu.push(0x1200995a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009920); }
 let mut pc: u32 = 0x12009920;
 loop { match pc {
 0x12009920 => {
  { let v = 0x12045618u32; cpu.push(v); }
  { let v = 0x120453ecu32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1204560cu32; cpu.push(v); }
  { let v: u32 = 0x12161860u32; cpu.ecx = v; }
  cpu.push(0x12009940); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009960); }
 let mut pc: u32 = 0x12009960;
 loop { match pc {
 0x12009960 => {
  { let v: u32 = 0x12161860u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009970); }
 let mut pc: u32 = 0x12009970;
 loop { match pc {
 0x12009970 => {
  cpu.push(0x12009975); f_12009980(cpu);
  pc = 0x120099a0; continue;
 }
 0x120099a0 => {
  { let v = 0x120099b0u32; cpu.push(v); }
  cpu.push(0x120099aa); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009980); }
 let mut pc: u32 = 0x12009980;
 loop { match pc {
 0x12009980 => {
  { let v = 0x12045680u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045678u32; cpu.push(v); }
  { let v: u32 = 0x120511f0u32; cpu.ecx = v; }
  cpu.push(0x1200999a); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120099b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120099b0); }
 let mut pc: u32 = 0x120099b0;
 loop { match pc {
 0x120099b0 => {
  { let v: u32 = 0x120511f0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120099c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120099c0); }
 let mut pc: u32 = 0x120099c0;
 loop { match pc {
 0x120099c0 => {
  cpu.push(0x120099c5); f_120099d0(cpu);
  pc = 0x120099f0; continue;
 }
 0x120099f0 => {
  { let v = 0x12009a00u32; cpu.push(v); }
  cpu.push(0x120099fa); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_120099d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x120099d0); }
 let mut pc: u32 = 0x120099d0;
 loop { match pc {
 0x120099d0 => {
  { let v = 0x12045704u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120456fcu32; cpu.push(v); }
  { let v: u32 = 0x12161420u32; cpu.ecx = v; }
  cpu.push(0x120099ea); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009a00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009a00); }
 let mut pc: u32 = 0x12009a00;
 loop { match pc {
 0x12009a00 => {
  { let v: u32 = 0x12161420u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009a10); }
 let mut pc: u32 = 0x12009a10;
 loop { match pc {
 0x12009a10 => {
  cpu.push(0x12009a15); f_12009a20(cpu);
  pc = 0x12009a40; continue;
 }
 0x12009a40 => {
  { let v = 0x12009a50u32; cpu.push(v); }
  cpu.push(0x12009a4a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009a20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009a20); }
 let mut pc: u32 = 0x12009a20;
 loop { match pc {
 0x12009a20 => {
  { let v = 0x120457a8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045798u32; cpu.push(v); }
  { let v: u32 = 0x12161290u32; cpu.ecx = v; }
  cpu.push(0x12009a3a); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009a50); }
 let mut pc: u32 = 0x12009a50;
 loop { match pc {
 0x12009a50 => {
  { let v: u32 = 0x12161290u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009a60); }
 let mut pc: u32 = 0x12009a60;
 loop { match pc {
 0x12009a60 => {
  cpu.push(0x12009a65); f_12009a70(cpu);
  pc = 0x12009aa0; continue;
 }
 0x12009aa0 => {
  { let v = 0x12009ab0u32; cpu.push(v); }
  cpu.push(0x12009aaa); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009a70); }
 let mut pc: u32 = 0x12009a70;
 loop { match pc {
 0x12009a70 => {
  { let v = 0x120458b0u32; cpu.push(v); }
  { let v = 0x120458a8u32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120458a8u32; cpu.push(v); }
  { let v: u32 = 0x12160c88u32; cpu.ecx = v; }
  cpu.push(0x12009a90); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009ab0); }
 let mut pc: u32 = 0x12009ab0;
 loop { match pc {
 0x12009ab0 => {
  { let v: u32 = 0x12160c88u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009ac0); }
 let mut pc: u32 = 0x12009ac0;
 loop { match pc {
 0x12009ac0 => {
  cpu.push(0x12009ac5); f_12009ad0(cpu);
  pc = 0x12009b00; continue;
 }
 0x12009b00 => {
  { let v = 0x12009b10u32; cpu.push(v); }
  cpu.push(0x12009b0a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009ad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009ad0); }
 let mut pc: u32 = 0x12009ad0;
 loop { match pc {
 0x12009ad0 => {
  { let v = 0x12045920u32; cpu.push(v); }
  { let v = 0x12045904u32; cpu.push(v); }
  { let v = 0x12045900u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120458f8u32; cpu.push(v); }
  { let v: u32 = 0x12161150u32; cpu.ecx = v; }
  cpu.push(0x12009af0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009b10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009b10); }
 let mut pc: u32 = 0x12009b10;
 loop { match pc {
 0x12009b10 => {
  { let v: u32 = 0x12161150u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009b20); }
 let mut pc: u32 = 0x12009b20;
 loop { match pc {
 0x12009b20 => {
  cpu.push(0x12009b25); f_12009b30(cpu);
  pc = 0x12009b60; continue;
 }
 0x12009b60 => {
  { let v = 0x12009b70u32; cpu.push(v); }
  cpu.push(0x12009b6a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009b30); }
 let mut pc: u32 = 0x12009b30;
 loop { match pc {
 0x12009b30 => {
  { let v = 0x12045a6cu32; cpu.push(v); }
  { let v = 0x12045a50u32; cpu.push(v); }
  { let v = 0x12045a4cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045a44u32; cpu.push(v); }
  { let v: u32 = 0x12051b08u32; cpu.ecx = v; }
  cpu.push(0x12009b50); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009b70); }
 let mut pc: u32 = 0x12009b70;
 loop { match pc {
 0x12009b70 => {
  { let v: u32 = 0x12051b08u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009b80); }
 let mut pc: u32 = 0x12009b80;
 loop { match pc {
 0x12009b80 => {
  cpu.push(0x12009b85); f_12009b90(cpu);
  pc = 0x12009bb0; continue;
 }
 0x12009bb0 => {
  { let v = 0x12009bc0u32; cpu.push(v); }
  cpu.push(0x12009bba); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009b90); }
 let mut pc: u32 = 0x12009b90;
 loop { match pc {
 0x12009b90 => {
  { let v = 0x12045b64u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045b5cu32; cpu.push(v); }
  { let v: u32 = 0x12050ed0u32; cpu.ecx = v; }
  cpu.push(0x12009baa); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009bc0); }
 let mut pc: u32 = 0x12009bc0;
 loop { match pc {
 0x12009bc0 => {
  { let v: u32 = 0x12050ed0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009bd0); }
 let mut pc: u32 = 0x12009bd0;
 loop { match pc {
 0x12009bd0 => {
  cpu.push(0x12009bd5); f_12009be0(cpu);
  pc = 0x12009c00; continue;
 }
 0x12009c00 => {
  { let v = 0x12009c10u32; cpu.push(v); }
  cpu.push(0x12009c0a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009be0); }
 let mut pc: u32 = 0x12009be0;
 loop { match pc {
 0x12009be0 => {
  { let v = 0x12045bacu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045ba0u32; cpu.push(v); }
  { let v: u32 = 0x120515b0u32; cpu.ecx = v; }
  cpu.push(0x12009bfa); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009c10); }
 let mut pc: u32 = 0x12009c10;
 loop { match pc {
 0x12009c10 => {
  { let v: u32 = 0x120515b0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009c20); }
 let mut pc: u32 = 0x12009c20;
 loop { match pc {
 0x12009c20 => {
  cpu.push(0x12009c25); f_12009c30(cpu);
  pc = 0x12009c50; continue;
 }
 0x12009c50 => {
  { let v = 0x12009c60u32; cpu.push(v); }
  cpu.push(0x12009c5a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009c30); }
 let mut pc: u32 = 0x12009c30;
 loop { match pc {
 0x12009c30 => {
  { let v = 0x12045c10u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045c08u32; cpu.push(v); }
  { let v: u32 = 0x121610a8u32; cpu.ecx = v; }
  cpu.push(0x12009c4a); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009c60); }
 let mut pc: u32 = 0x12009c60;
 loop { match pc {
 0x12009c60 => {
  { let v: u32 = 0x121610a8u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009c70); }
 let mut pc: u32 = 0x12009c70;
 loop { match pc {
 0x12009c70 => {
  cpu.push(0x12009c75); f_12009c80(cpu);
  pc = 0x12009cb0; continue;
 }
 0x12009cb0 => {
  { let v = 0x12009cc0u32; cpu.push(v); }
  cpu.push(0x12009cba); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009c80); }
 let mut pc: u32 = 0x12009c80;
 loop { match pc {
 0x12009c80 => {
  { let v = 0x12045c7cu32; cpu.push(v); }
  { let v = 0x12045c74u32; cpu.push(v); }
  { let v = 0x12045c70u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045c64u32; cpu.push(v); }
  { let v: u32 = 0x120516f0u32; cpu.ecx = v; }
  cpu.push(0x12009ca0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009cc0); }
 let mut pc: u32 = 0x12009cc0;
 loop { match pc {
 0x12009cc0 => {
  { let v: u32 = 0x120516f0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009cd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009cd0); }
 let mut pc: u32 = 0x12009cd0;
 loop { match pc {
 0x12009cd0 => {
  cpu.push(0x12009cd5); f_12009ce0(cpu);
  pc = 0x12009d10; continue;
 }
 0x12009d10 => {
  { let v = 0x12009d20u32; cpu.push(v); }
  cpu.push(0x12009d1a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009ce0); }
 let mut pc: u32 = 0x12009ce0;
 loop { match pc {
 0x12009ce0 => {
  { let v = 0x12045d04u32; cpu.push(v); }
  { let v = 0x12045cfcu32; cpu.push(v); }
  { let v = 0x12044a34u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045cf0u32; cpu.push(v); }
  { let v: u32 = 0x12051470u32; cpu.ecx = v; }
  cpu.push(0x12009d00); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009d20); }
 let mut pc: u32 = 0x12009d20;
 loop { match pc {
 0x12009d20 => {
  { let v: u32 = 0x12051470u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009d30); }
 let mut pc: u32 = 0x12009d30;
 loop { match pc {
 0x12009d30 => {
  cpu.push(0x12009d35); f_12009d40(cpu);
  pc = 0x12009d60; continue;
 }
 0x12009d60 => {
  { let v = 0x12009d70u32; cpu.push(v); }
  cpu.push(0x12009d6a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009d40); }
 let mut pc: u32 = 0x12009d40;
 loop { match pc {
 0x12009d40 => {
  { let v = 0x12045d94u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045d88u32; cpu.push(v); }
  { let v: u32 = 0x12050b50u32; cpu.ecx = v; }
  cpu.push(0x12009d5a); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009d70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009d70); }
 let mut pc: u32 = 0x12009d70;
 loop { match pc {
 0x12009d70 => {
  { let v: u32 = 0x12050b50u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009d80); }
 let mut pc: u32 = 0x12009d80;
 loop { match pc {
 0x12009d80 => {
  cpu.push(0x12009d85); f_12009d90(cpu);
  pc = 0x12009db0; continue;
 }
 0x12009db0 => {
  { let v = 0x12009dc0u32; cpu.push(v); }
  cpu.push(0x12009dba); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009d90); }
 let mut pc: u32 = 0x12009d90;
 loop { match pc {
 0x12009d90 => {
  { let v = 0x12045e20u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045e10u32; cpu.push(v); }
  { let v: u32 = 0x12051c00u32; cpu.ecx = v; }
  cpu.push(0x12009daa); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009dc0); }
 let mut pc: u32 = 0x12009dc0;
 loop { match pc {
 0x12009dc0 => {
  { let v: u32 = 0x12051c00u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009dd0); }
 let mut pc: u32 = 0x12009dd0;
 loop { match pc {
 0x12009dd0 => {
  cpu.push(0x12009dd5); f_12009de0(cpu);
  pc = 0x12009e00; continue;
 }
 0x12009e00 => {
  { let v = 0x12009e10u32; cpu.push(v); }
  cpu.push(0x12009e0a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009de0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009de0); }
 let mut pc: u32 = 0x12009de0;
 loop { match pc {
 0x12009de0 => {
  { let v = 0x12045ea8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045e94u32; cpu.push(v); }
  { let v: u32 = 0x12051ab8u32; cpu.ecx = v; }
  cpu.push(0x12009dfa); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009e10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009e10); }
 let mut pc: u32 = 0x12009e10;
 loop { match pc {
 0x12009e10 => {
  { let v: u32 = 0x12051ab8u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009e20); }
 let mut pc: u32 = 0x12009e20;
 loop { match pc {
 0x12009e20 => {
  cpu.push(0x12009e25); f_12009e30(cpu);
  pc = 0x12009e60; continue;
 }
 0x12009e60 => {
  { let v = 0x12009e70u32; cpu.push(v); }
  cpu.push(0x12009e6a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009e30); }
 let mut pc: u32 = 0x12009e30;
 loop { match pc {
 0x12009e30 => {
  { let v = 0x12045f40u32; cpu.push(v); }
  { let v = 0x12045f2cu32; cpu.push(v); }
  { let v = 0x12045f28u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045f1cu32; cpu.push(v); }
  { let v: u32 = 0x12051888u32; cpu.ecx = v; }
  cpu.push(0x12009e50); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009e70); }
 let mut pc: u32 = 0x12009e70;
 loop { match pc {
 0x12009e70 => {
  { let v: u32 = 0x12051888u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009e80); }
 let mut pc: u32 = 0x12009e80;
 loop { match pc {
 0x12009e80 => {
  cpu.push(0x12009e85); f_12009e90(cpu);
  pc = 0x12009ec0; continue;
 }
 0x12009ec0 => {
  { let v = 0x12009ed0u32; cpu.push(v); }
  cpu.push(0x12009eca); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009e90); }
 let mut pc: u32 = 0x12009e90;
 loop { match pc {
 0x12009e90 => {
  { let v = 0x12045ff8u32; cpu.push(v); }
  { let v = 0x12045fecu32; cpu.push(v); }
  { let v = 0x12044a34u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12045fdcu32; cpu.push(v); }
  { let v: u32 = 0x121617c0u32; cpu.ecx = v; }
  cpu.push(0x12009eb0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009ed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009ed0); }
 let mut pc: u32 = 0x12009ed0;
 loop { match pc {
 0x12009ed0 => {
  { let v: u32 = 0x121617c0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009ee0); }
 let mut pc: u32 = 0x12009ee0;
 loop { match pc {
 0x12009ee0 => {
  cpu.push(0x12009ee5); f_12009ef0(cpu);
  pc = 0x12009f20; continue;
 }
 0x12009f20 => {
  { let v = 0x12009f30u32; cpu.push(v); }
  cpu.push(0x12009f2a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009ef0); }
 let mut pc: u32 = 0x12009ef0;
 loop { match pc {
 0x12009ef0 => {
  { let v = 0x12046098u32; cpu.push(v); }
  { let v = 0x12045fecu32; cpu.push(v); }
  { let v = 0x12044a34u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1204608cu32; cpu.push(v); }
  { let v: u32 = 0x12161008u32; cpu.ecx = v; }
  cpu.push(0x12009f10); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009f30); }
 let mut pc: u32 = 0x12009f30;
 loop { match pc {
 0x12009f30 => {
  { let v: u32 = 0x12161008u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009f40); }
 let mut pc: u32 = 0x12009f40;
 loop { match pc {
 0x12009f40 => {
  cpu.push(0x12009f45); f_12009f50(cpu);
  pc = 0x12009f80; continue;
 }
 0x12009f80 => {
  { let v = 0x12009f90u32; cpu.push(v); }
  cpu.push(0x12009f8a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009f50); }
 let mut pc: u32 = 0x12009f50;
 loop { match pc {
 0x12009f50 => {
  { let v = 0x120460c4u32; cpu.push(v); }
  { let v = 0x12045fecu32; cpu.push(v); }
  { let v = 0x12044a34u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120460b8u32; cpu.push(v); }
  { let v: u32 = 0x120514c0u32; cpu.ecx = v; }
  cpu.push(0x12009f70); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009f90); }
 let mut pc: u32 = 0x12009f90;
 loop { match pc {
 0x12009f90 => {
  { let v: u32 = 0x120514c0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009fa0); }
 let mut pc: u32 = 0x12009fa0;
 loop { match pc {
 0x12009fa0 => {
  cpu.push(0x12009fa5); f_12009fb0(cpu);
  pc = 0x12009fe0; continue;
 }
 0x12009fe0 => {
  { let v = 0x12009ff0u32; cpu.push(v); }
  cpu.push(0x12009fea); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009fb0); }
 let mut pc: u32 = 0x12009fb0;
 loop { match pc {
 0x12009fb0 => {
  { let v = 0x12046114u32; cpu.push(v); }
  { let v = 0x120460ecu32; cpu.push(v); }
  { let v = 0x120460e4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12044a38u32; cpu.push(v); }
  { let v: u32 = 0x12051290u32; cpu.ecx = v; }
  cpu.push(0x12009fd0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_12009ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x12009ff0); }
 let mut pc: u32 = 0x12009ff0;
 loop { match pc {
 0x12009ff0 => {
  { let v: u32 = 0x12051290u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a000); }
 let mut pc: u32 = 0x1200a000;
 loop { match pc {
 0x1200a000 => {
  cpu.push(0x1200a005); f_1200a010(cpu);
  pc = 0x1200a040; continue;
 }
 0x1200a040 => {
  { let v = 0x1200a050u32; cpu.push(v); }
  cpu.push(0x1200a04a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a010); }
 let mut pc: u32 = 0x1200a010;
 loop { match pc {
 0x1200a010 => {
  { let v = 0x12046144u32; cpu.push(v); }
  { let v = 0x1204613cu32; cpu.push(v); }
  { let v = 0x1204517cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12046130u32; cpu.push(v); }
  { let v: u32 = 0x120517e8u32; cpu.ecx = v; }
  cpu.push(0x1200a030); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a050); }
 let mut pc: u32 = 0x1200a050;
 loop { match pc {
 0x1200a050 => {
  { let v: u32 = 0x120517e8u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a060); }
 let mut pc: u32 = 0x1200a060;
 loop { match pc {
 0x1200a060 => {
  cpu.push(0x1200a065); f_1200a070(cpu);
  pc = 0x1200a0a0; continue;
 }
 0x1200a0a0 => {
  { let v = 0x1200a0b0u32; cpu.push(v); }
  cpu.push(0x1200a0aa); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a070); }
 let mut pc: u32 = 0x1200a070;
 loop { match pc {
 0x1200a070 => {
  { let v = 0x120461a0u32; cpu.push(v); }
  { let v = 0x12046180u32; cpu.push(v); }
  { let v = 0x1204617cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12046170u32; cpu.push(v); }
  { let v: u32 = 0x12051240u32; cpu.ecx = v; }
  cpu.push(0x1200a090); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a0b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a0b0); }
 let mut pc: u32 = 0x1200a0b0;
 loop { match pc {
 0x1200a0b0 => {
  { let v: u32 = 0x12051240u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a0c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a0c0); }
 let mut pc: u32 = 0x1200a0c0;
 loop { match pc {
 0x1200a0c0 => {
  cpu.push(0x1200a0c5); f_1200a0d0(cpu);
  pc = 0x1200a100; continue;
 }
 0x1200a100 => {
  { let v = 0x1200a110u32; cpu.push(v); }
  cpu.push(0x1200a10a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a0d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a0d0); }
 let mut pc: u32 = 0x1200a0d0;
 loop { match pc {
 0x1200a0d0 => {
  { let v = 0x120461e4u32; cpu.push(v); }
  { let v = 0x120461d4u32; cpu.push(v); }
  { let v = 0x12044a34u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120461ccu32; cpu.push(v); }
  { let v: u32 = 0x12161330u32; cpu.ecx = v; }
  cpu.push(0x1200a0f0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a110); }
 let mut pc: u32 = 0x1200a110;
 loop { match pc {
 0x1200a110 => {
  { let v: u32 = 0x12161330u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a120); }
 let mut pc: u32 = 0x1200a120;
 loop { match pc {
 0x1200a120 => {
  cpu.push(0x1200a125); f_1200a130(cpu);
  pc = 0x1200a160; continue;
 }
 0x1200a160 => {
  { let v = 0x1200a170u32; cpu.push(v); }
  cpu.push(0x1200a16a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a130); }
 let mut pc: u32 = 0x1200a130;
 loop { match pc {
 0x1200a130 => {
  { let v = 0x1204624cu32; cpu.push(v); }
  { let v = 0x1204621cu32; cpu.push(v); }
  { let v = 0x12046210u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12046204u32; cpu.push(v); }
  { let v: u32 = 0x120519c8u32; cpu.ecx = v; }
  cpu.push(0x1200a150); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a170); }
 let mut pc: u32 = 0x1200a170;
 loop { match pc {
 0x1200a170 => {
  { let v: u32 = 0x120519c8u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a180); }
 let mut pc: u32 = 0x1200a180;
 loop { match pc {
 0x1200a180 => {
  cpu.push(0x1200a185); f_1200a190(cpu);
  pc = 0x1200a1c0; continue;
 }
 0x1200a1c0 => {
  { let v = 0x1200a1d0u32; cpu.push(v); }
  cpu.push(0x1200a1ca); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a190); }
 let mut pc: u32 = 0x1200a190;
 loop { match pc {
 0x1200a190 => {
  { let v = 0x12046294u32; cpu.push(v); }
  { let v = 0x1204621cu32; cpu.push(v); }
  { let v = 0x12046210u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1204628cu32; cpu.push(v); }
  { let v: u32 = 0x12161a58u32; cpu.ecx = v; }
  cpu.push(0x1200a1b0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a1d0); }
 let mut pc: u32 = 0x1200a1d0;
 loop { match pc {
 0x1200a1d0 => {
  { let v: u32 = 0x12161a58u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a1e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a1e0); }
 let mut pc: u32 = 0x1200a1e0;
 loop { match pc {
 0x1200a1e0 => {
  cpu.push(0x1200a1e5); f_1200a1f0(cpu);
  pc = 0x1200a210; continue;
 }
 0x1200a210 => {
  { let v = 0x1200a220u32; cpu.push(v); }
  cpu.push(0x1200a21a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a1f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a1f0); }
 let mut pc: u32 = 0x1200a1f0;
 loop { match pc {
 0x1200a1f0 => {
  { let v = 0x120462c8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120462bcu32; cpu.push(v); }
  { let v: u32 = 0x12051928u32; cpu.ecx = v; }
  cpu.push(0x1200a20a); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a220); }
 let mut pc: u32 = 0x1200a220;
 loop { match pc {
 0x1200a220 => {
  { let v: u32 = 0x12051928u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a230); }
 let mut pc: u32 = 0x1200a230;
 loop { match pc {
 0x1200a230 => {
  cpu.push(0x1200a235); f_1200a240(cpu);
  pc = 0x1200a270; continue;
 }
 0x1200a270 => {
  { let v = 0x1200a280u32; cpu.push(v); }
  cpu.push(0x1200a27a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a240); }
 let mut pc: u32 = 0x1200a240;
 loop { match pc {
 0x1200a240 => {
  { let v = 0x12046350u32; cpu.push(v); }
  { let v = 0x12046330u32; cpu.push(v); }
  { let v = 0x12046328u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12046320u32; cpu.push(v); }
  { let v: u32 = 0x12051740u32; cpu.ecx = v; }
  cpu.push(0x1200a260); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a280); }
 let mut pc: u32 = 0x1200a280;
 loop { match pc {
 0x1200a280 => {
  { let v: u32 = 0x12051740u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a290); }
 let mut pc: u32 = 0x1200a290;
 loop { match pc {
 0x1200a290 => {
  cpu.push(0x1200a295); f_1200a2a0(cpu);
  pc = 0x1200a2d0; continue;
 }
 0x1200a2d0 => {
  { let v = 0x1200a2e0u32; cpu.push(v); }
  cpu.push(0x1200a2da); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a2a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a2a0); }
 let mut pc: u32 = 0x1200a2a0;
 loop { match pc {
 0x1200a2a0 => {
  { let v = 0x120463c0u32; cpu.push(v); }
  { let v = 0x12046394u32; cpu.push(v); }
  { let v = 0x1204638cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1204637cu32; cpu.push(v); }
  { let v: u32 = 0x12051ca0u32; cpu.ecx = v; }
  cpu.push(0x1200a2c0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a2e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a2e0); }
 let mut pc: u32 = 0x1200a2e0;
 loop { match pc {
 0x1200a2e0 => {
  { let v: u32 = 0x12051ca0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a2f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a2f0); }
 let mut pc: u32 = 0x1200a2f0;
 loop { match pc {
 0x1200a2f0 => {
  cpu.push(0x1200a2f5); f_1200a300(cpu);
  pc = 0x1200a330; continue;
 }
 0x1200a330 => {
  { let v = 0x1200a340u32; cpu.push(v); }
  cpu.push(0x1200a33a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a300); }
 let mut pc: u32 = 0x1200a300;
 loop { match pc {
 0x1200a300 => {
  { let v = 0x120464e4u32; cpu.push(v); }
  { let v = 0x120464b0u32; cpu.push(v); }
  { let v = 0x120464a4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12046498u32; cpu.push(v); }
  { let v: u32 = 0x12050e30u32; cpu.ecx = v; }
  cpu.push(0x1200a320); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a340); }
 let mut pc: u32 = 0x1200a340;
 loop { match pc {
 0x1200a340 => {
  { let v: u32 = 0x12050e30u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a350); }
 let mut pc: u32 = 0x1200a350;
 loop { match pc {
 0x1200a350 => {
  cpu.push(0x1200a355); f_1200a360(cpu);
  pc = 0x1200a390; continue;
 }
 0x1200a390 => {
  { let v = 0x1200a3a0u32; cpu.push(v); }
  cpu.push(0x1200a39a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a360); }
 let mut pc: u32 = 0x1200a360;
 loop { match pc {
 0x1200a360 => {
  { let v = 0x120465f0u32; cpu.push(v); }
  { let v = 0x120465c8u32; cpu.push(v); }
  { let v = 0x120465c0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120465b8u32; cpu.push(v); }
  { let v: u32 = 0x121612e0u32; cpu.ecx = v; }
  cpu.push(0x1200a380); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a3a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a3a0); }
 let mut pc: u32 = 0x1200a3a0;
 loop { match pc {
 0x1200a3a0 => {
  { let v: u32 = 0x121612e0u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a3b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a3b0); }
 let mut pc: u32 = 0x1200a3b0;
 loop { match pc {
 0x1200a3b0 => {
  cpu.push(0x1200a3b5); f_1200a3c0(cpu);
  pc = 0x1200a3f0; continue;
 }
 0x1200a3f0 => {
  { let v = 0x1200a400u32; cpu.push(v); }
  cpu.push(0x1200a3fa); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a3c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a3c0); }
 let mut pc: u32 = 0x1200a3c0;
 loop { match pc {
 0x1200a3c0 => {
  { let v = 0x120466d0u32; cpu.push(v); }
  { let v = 0x12044c78u32; cpu.push(v); }
  { let v = 0x12044c70u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120466c4u32; cpu.push(v); }
  { let v: u32 = 0x12051c50u32; cpu.ecx = v; }
  cpu.push(0x1200a3e0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a400); }
 let mut pc: u32 = 0x1200a400;
 loop { match pc {
 0x1200a400 => {
  { let v: u32 = 0x12051c50u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a410); }
 let mut pc: u32 = 0x1200a410;
 loop { match pc {
 0x1200a410 => {
  cpu.push(0x1200a415); f_1200a420(cpu);
  pc = 0x1200a450; continue;
 }
 0x1200a450 => {
  { let v = 0x1200a460u32; cpu.push(v); }
  cpu.push(0x1200a45a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a420); }
 let mut pc: u32 = 0x1200a420;
 loop { match pc {
 0x1200a420 => {
  { let v = 0x12046704u32; cpu.push(v); }
  { let v = 0x12045298u32; cpu.push(v); }
  { let v = 0x1204487cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x120466f8u32; cpu.push(v); }
  { let v: u32 = 0x12051b58u32; cpu.ecx = v; }
  cpu.push(0x1200a440); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a460); }
 let mut pc: u32 = 0x1200a460;
 loop { match pc {
 0x1200a460 => {
  { let v: u32 = 0x12051b58u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a470); }
 let mut pc: u32 = 0x1200a470;
 loop { match pc {
 0x1200a470 => {
  cpu.push(0x1200a475); f_1200a480(cpu);
  pc = 0x1200a4b0; continue;
 }
 0x1200a4b0 => {
  { let v = 0x1200a4c0u32; cpu.push(v); }
  cpu.push(0x1200a4ba); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a480); }
 let mut pc: u32 = 0x1200a480;
 loop { match pc {
 0x1200a480 => {
  { let v = 0x1204673cu32; cpu.push(v); }
  { let v = 0x12046730u32; cpu.push(v); }
  { let v = 0x12045c70u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12046724u32; cpu.push(v); }
  { let v: u32 = 0x12161aa8u32; cpu.ecx = v; }
  cpu.push(0x1200a4a0); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a4c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a4c0); }
 let mut pc: u32 = 0x1200a4c0;
 loop { match pc {
 0x1200a4c0 => {
  { let v: u32 = 0x12161aa8u32; cpu.ecx = v; }
  f_1202fea0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a4d0); }
 let mut pc: u32 = 0x1200a4d0;
 loop { match pc {
 0x1200a4d0 => {
  cpu.push(0x1200a4d5); f_1200a4e0(cpu);
  pc = 0x1200a500; continue;
 }
 0x1200a500 => {
  { let v = 0x1200a510u32; cpu.push(v); }
  cpu.push(0x1200a50a); f_120345b9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1200a4e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1200a4e0); }
 let mut pc: u32 = 0x1200a4e0;
 loop { match pc {
 0x1200a4e0 => {
  { let v = 0x12046780u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x12046774u32; cpu.push(v); }
  { let v: u32 = 0x12160c38u32; cpu.ecx = v; }
  cpu.push(0x1200a4fa); f_1202f710(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
