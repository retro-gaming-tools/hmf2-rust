#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_00462a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462a40); }
 let mut pc: u32 = 0x462a40;
 loop { match pc {
 0x462a40 => {
  { let v: u8 = cpu.r8(0xcdc788u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x462a5b; continue; }
  pc = 0x462a4c; continue;
 }
 0x462a4c => {
  { let v: u32 = 0x45000000u32; cpu.w32(0xcdc574u32, v); }
  pc = 0x462b09; continue;
 }
 0x462a5b => {
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x462a63; continue;
 }
 0x462a63 => {
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x462a73; continue; }
  pc = 0x462a68; continue;
 }
 0x462a68 => {
  { let v: u32 = cpu.r32(0xcdc55cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x462a7d; continue;
 }
 0x462a73 => {
  { let v: u32 = cpu.r32(0xcdc568u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x462a7d; continue;
 }
 0x462a7d => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x462a8d; continue; }
  pc = 0x462a82; continue;
 }
 0x462a82 => {
  { let v: u32 = cpu.r32(0xcdc560u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x462a97; continue;
 }
 0x462a8d => {
  { let v: u32 = cpu.r32(0xcdc56cu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x462a97; continue;
 }
 0x462a97 => {
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x462aa4; continue; }
  pc = 0x462a9c; continue;
 }
 0x462a9c => {
  { let v = cpu.rf32(0xcdc564u32); cpu.fpush(v); }
  pc = 0x462aaa; continue;
 }
 0x462aa4 => {
  { let v = cpu.rf32(0xcdc570u32); cpu.fpush(v); }
  pc = 0x462aaa; continue;
 }
 0x462aaa => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xcdc378u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xcdc37cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) - cpu.rf32(0xcdc380u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x462af7; continue; }
  pc = 0x462af1; continue;
 }
 0x462af1 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x462af7; continue;
 }
 0x462af7 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if (cpu.sf != cpu.of) { pc = 0x462a63; continue; }
  pc = 0x462b01; continue;
 }
 0x462b01 => {
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc574u32, v); cpu.fpop(); }
  pc = 0x462b09; continue;
 }
 0x462b09 => {
  { let v: u32 = cpu.r32(0xd3e434u32); cpu.eax = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.rf32(0xcdc574u32); cpu.fpush(v); }
  { let v = cpu.rf32(0xcdc750u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d57a0u32); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcdc4c8u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcdc4e8u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcdc4bcu32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcdc4ecu32, v); }
  { cpu.c2 = false; let a = cpu.st(0); cpu.set_st(0, a.tan()); cpu.fpush(1.0); }
  { let v: u32 = 0x0u32; cpu.w32(0xcdc4c0u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcdc4d0u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcdc4c4u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcdc4d4u32, v); }
  { let v: u32 = 0xbf800000u32; cpu.w32(0xcdc4e4u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcdc4f4u32, v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc74cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d57a0u32); cpu.set_st(0, v); }
  { cpu.c2 = false; let a = cpu.st(0); cpu.set_st(0, a.tan()); cpu.fpush(1.0); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(4); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(4); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(5); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(7); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(6); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc4b8u32, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) + cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc4d8u32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc4ccu32, v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc4dcu32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc4e0u32, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5ef0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc4f0u32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00462c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462c30); }
 let mut pc: u32 = 0x462c30;
 loop { match pc {
 0x462c30 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.rf32(0xcdc4b0u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5f00u32); cpu.set_st(0, v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d5ef8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc384u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.rf32(0xcdc388u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc4fcu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc38cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc510u32, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc500u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc390u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc514u32, v); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc4f8u32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc394u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc4fcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc4fcu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc398u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc500u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc500u32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcdc50cu32, v); cpu.fpop(); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcdc390u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc50cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc50cu32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcdc394u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc510u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc510u32, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0xcdc398u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc514u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc514u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc4b4u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5f00u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x4d5ef8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc384u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.rf32(0xcdc388u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc524u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc38cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc528u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc39cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc520u32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc3a0u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc524u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc524u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc3a4u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc528u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc528u32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcdc534u32, v); cpu.fpop(); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcdc39cu32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdc538u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc53cu32, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc534u32); cpu.set_st(0, v); }
  { let v: u32 = 0xcdc500u32; cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0xcdc534u32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcdc3a0u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc538u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc538u32, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0xcdc3a4u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc53cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc53cu32, v); cpu.fpop(); }
  pc = 0x462df7; continue;
 }
 0x462df7 => {
  { let v: u8 = 0x3u8; cpu.w8(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.rf32(0xcdc37cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc380u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc378u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  cpu.push(0x462e24); f_0043c110(cpu);
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, 0xcdc550u32); }
  if (cpu.sf != cpu.of) { pc = 0x462df7; continue; }
  pc = 0x462e32; continue;
 }
 0x462e32 => {
  { let v: u32 = cpu.r32(0xcdc688u32); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x462e54; continue; }
  pc = 0x462e3d; continue;
 }
 0x462e3d => {
  { let v: u32 = cpu.esi; cpu.w32(0xcdc5e4u32, v); }
  pc = 0x462e43; continue;
 }
 0x462e43 => {
  { let v: u32 = cpu.esi; cpu.w32(0xcdc5dcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdc5e0u32, v); }
  pc = 0x462e4f; continue;
 }
 0x462e4f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x462e54 => {
  { let v: u32 = cpu.r32(0xd3e418u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x462ea1; continue; }
  pc = 0x462e5e; continue;
 }
 0x462e5e => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd3e3f4u32); cpu.edx = v; }
  { let v = 0xcdc5f0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc5e4u32, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = 0xcdc5ecu32; cpu.push(v); }
  { let v = 0xcdc5e8u32; cpu.push(v); }
  { let v = 0x4df804u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x462e8a); f_004c2452(cpu);
  { let v: u32 = cpu.r32(0xd3cf74u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.edx)), cpu.esi); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc5f4u32, v); }
  pc = 0x462ea1; continue;
 }
 0x462ea1 => {
  { let v = cpu.rf32(0xcdc5e4u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x462e43; continue; }
  pc = 0x462eb4; continue;
 }
 0x462eb4 => {
  { let v = cpu.rf32(0x4d53e8u32); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf32(0xcdc5e4u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xcdc5e4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcdc5e8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcdc5ecu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc578u32, v); }
  { let v: u32 = cpu.r32(0xcdc5f0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc5a4u32, v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc5acu32, v); }
  { let v: u32 = cpu.r32(0xcdc5e8u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcdc5a8u32, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc57cu32, v); cpu.fpop(); }
  cpu.push(0x462f01); f_0043bbf0(cpu);
  { let v = cpu.rf32(0xcdc5e4u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcdc384u32); cpu.set_st(0, v); }
  { let v = 0xcdc548u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc59cu32, v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0xcdc5a0u32, v); }
  { let v: u8 = 0x3u8; cpu.w8(0xcdc558u32, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc378u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc5e4u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcdc388u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc37cu32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc5e4u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcdc38cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0xcdc380u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc384u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5700u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc548u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc388u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5700u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc54cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc38cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4d5700u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcdc550u32, v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc54cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc548u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcdc554u32, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x462faf); f_0043c110(cpu);
  { let v: u32 = cpu.r32(0xd3cf58u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  { let v: u32 = cpu.r32(0xcdc5f4u32); cpu.edx = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc5dcu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcdc5e0u32, v); }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x462e4f; continue; }
  pc = 0x462fdc; continue;
 }
 0x462fdc => {
  { let v: u32 = cpu.r32(0xcdc5e4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xb64u32; cpu.push(v); }
  let t = cpu.r32(0xcdbb5cu32); cpu.push(0x462fed); cpu.call(t);
  { let v = cpu.rf32(0xcdc5e8u32); cpu.fpush(v); }
  { let v = cpu.rf32(0xcdc5f8u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xcdc5ecu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcdc5f0u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xb66u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc5f8u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc5f8u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xcdba9cu32); cpu.push(0x463049); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00463050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463050); }
 let mut pc: u32 = 0x463050;
 loop { match pc {
 0x463050 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x4u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x8u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  { let v = cpu.rf32(0x4d5338u32); cpu.fpush(v); }
  pc = 0x46309e; continue;
 }
 0x46309e => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xcu32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffff4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffff0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(2) + cpu.st(0); cpu.set_st(2, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffff4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(3) + cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.set_st(0, v); }
  { let v = cpu.st(3) + cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  if !cpu.zf { pc = 0x46309e; continue; }
  pc = 0x4630d4; continue;
 }
 0x4630d4 => {
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004630f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4630f0); }
 let mut pc: u32 = 0x4630f0;
 loop { match pc {
 0x4630f0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ebx); cpu.edi = v; }
  { let v: u32 = 0x3u32; cpu.ebx = v; }
  pc = 0x46311a; continue;
 }
 0x46311a => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx.wrapping_add(0xcu32); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.edx, 0xcu32); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xfffffff4u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xffffffecu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffff4u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x46311a; continue; }
  pc = 0x463156; continue;
 }
 0x463156 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00463160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463160); }
 let mut pc: u32 = 0x463160;
 loop { match pc {
 0x463160 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.esi; cpu.push(v); }
  if !cpu.zf { pc = 0x46318d; continue; }
  pc = 0x46316c; continue;
 }
 0x46316c => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46318d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4631f6; continue; }
  pc = 0x463194; continue;
 }
 0x463194 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x46316c; continue; }
  pc = 0x463199; continue;
 }
 0x463199 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x4631cf); f_0043cc30(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4631f6 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00463210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463210); }
 let mut pc: u32 = 0x463210;
 loop { match pc {
 0x463210 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x463229); f_00463160(cpu);
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x46324e); f_0043d090(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x463259); f_0043c5f0(cpu);
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3feu32); }
  if cpu.zf { pc = 0x46344d; continue; }
  pc = 0x46326b; continue;
 }
 0x46326b => {
  { let v: u32 = cpu.r32(0xcdc8b8u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc368u32, v); }
  { let v = 0xcdc608u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.ecx = v; }
  { let v = 0xcdc378u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc1bcu32, v); }
  cpu.push(0x463298); f_004626a0(cpu);
  { let v = cpu.rf32(0xcdc62cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc620u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc614u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc630u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc624u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc618u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc634u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc628u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc61cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc610u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc60cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc608u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc610u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc60cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc608u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.rf32(0xcdc62cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc620u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc614u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc630u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc624u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc618u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc634u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc628u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc61cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let v = cpu.rf32(0xcdc62cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc620u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc614u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc630u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc624u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc618u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc634u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.rf32(0xcdc628u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcdc61cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x46345c; continue;
 }
 0x46344d => {
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.movs(4, true); }
  pc = 0x46345c; continue;
 }
 0x46345c => {
  { let v: u32 = cpu.r32(0xcdc8b4u32); cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4634bf; continue; }
  pc = 0x463468; continue;
 }
 0x463468 => {
  { let v: u32 = cpu.r32(0xcdc8b8u32); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.edi = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x463475; continue;
 }
 0x463475 => {
  { cpu.sub32(cpu.r32(0xffffffb8u32.wrapping_add(cpu.ecx)), cpu.edi); }
  if !cpu.zf { pc = 0x4634b4; continue; }
  pc = 0x46347a; continue;
 }
 0x46347a => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) - cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5ea0u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x4634b2; continue; }
  pc = 0x4634a3; continue;
 }
 0x4634a3 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5f04u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x4634c9; continue; }
  pc = 0x4634b0; continue;
 }
 0x4634b0 => {
  pc = 0x4634b4; continue;
 }
 0x4634b2 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x4634b4; continue;
 }
 0x4634b4 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1a8u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x463475; continue; }
  pc = 0x4634bf; continue;
 }
 0x4634bf => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4634c9 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x4635a1; continue; }
  pc = 0x4634ef; continue;
 }
 0x4634ef => {
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x4635a1; continue; }
  pc = 0x4634ff; continue;
 }
 0x4634ff => {
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x4635a1; continue; }
  pc = 0x463510; continue;
 }
 0x463510 => {
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.rf32(0x667264u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xcu32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x667268u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0x66726cu32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4635a1 => {
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffd4u32); cpu.ecx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x463606); f_0043bf10(cpu);
  { let v = cpu.rf32(0x667264u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x667268u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x66726cu32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x667264u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x18u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x667268u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x1cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x66726cu32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x20u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00463670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463670); }
 let mut pc: u32 = 0x463670;
 loop { match pc {
 0x463670 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xb8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x47c35000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x4636bb; continue; }
  pc = 0x46369e; continue;
 }
 0x46369e => {
  { let v = 0x4f4044u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x4636ab); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4636ae; continue;
 }
 0x4636ae => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xb8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4636bb => {
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3feu32); }
  if cpu.zf { pc = 0x4636f0; continue; }
  pc = 0x4636c9; continue;
 }
 0x4636c9 => {
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v = 0xcdc378u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8b8u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(8)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4636eb); f_004626a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x463700; continue;
 }
 0x4636f0 => {
  { let v: u32 = 0x1fu32; cpu.ecx = v; }
  { let v: u32 = 0xcdc3f4u32; cpu.esi = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.movs(4, true); }
  pc = 0x463700; continue;
 }
 0x463700 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4637a9; continue; }
  pc = 0x46370f; continue;
 }
 0x46370f => {
  { let v: u32 = 0x2cu32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  pc = 0x463712; continue;
 }
 0x463712 => {
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0xcdc4b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  cpu.push(0x463731); f_00462620(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  pc = 0x46373a; continue;
 }
 0x46373a => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x463750; continue; }
  pc = 0x463747; continue;
 }
 0x463747 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x463767; continue;
 }
 0x463750 => {
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x46376b; continue; }
  pc = 0x46375f; continue;
 }
 0x46375f => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x463767; continue;
 }
 0x463767 => {
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.esi | cpu.eax; cpu.esi = v; }
  pc = 0x46376b; continue;
 }
 0x46376b => {
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.edx, 0x6u32); }
  if (cpu.sf != cpu.of) { pc = 0x46373a; continue; }
  pc = 0x463776; continue;
 }
 0x463776 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi | cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x20u32); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x463712; continue; }
  pc = 0x4637a1; continue;
 }
 0x4637a1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4637b9; continue; }
  pc = 0x4637a9; continue;
 }
 0x4637a9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xb8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4637b9 => {
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0xacu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x4637d7; continue; }
  pc = 0x4637d3; continue;
 }
 0x4637d3 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x4637dc; continue;
 }
 0x4637d7 => {
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  pc = 0x4637dc; continue;
 }
 0x4637dc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x55555556u32; cpu.eax = v; }
  { let v = cpu.ecx; cpu.imul32(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 31u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x463891; continue; }
  pc = 0x463800; continue;
 }
 0x463800 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x463802; continue;
 }
 0x463802 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 5u32); cpu.ecx = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x7cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x80u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x84u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if cpu.zf { pc = 0x463856; continue; }
  pc = 0x463836; continue;
 }
 0x463836 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x463840); f_0043c630(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fcom(a, b);  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x463854; continue; }
  pc = 0x46384e; continue;
 }
 0x46384e => {
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x463856; continue;
 }
 0x463854 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x463856; continue;
 }
 0x463856 => {
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x463880; continue; }
  pc = 0x46387c; continue;
 }
 0x46387c => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x463880; continue;
 }
 0x463880 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x463802; continue; }
  pc = 0x463891; continue;
 }
 0x463891 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4638a9; continue; }
  pc = 0x463899; continue;
 }
 0x463899 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xb8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4638a9 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x4636ae; continue; }
  pc = 0x4638b1; continue;
 }
 0x4638b1 => {
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xacu32.wrapping_add(cpu.eax)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x4636ae; continue; }
  pc = 0x4638cd; continue;
 }
 0x4638cd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xb8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004638e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4638e0); }
 let mut pc: u32 = 0x4638e0;
 loop { match pc {
 0x4638e0 => {
  { let v: u32 = cpu.r32(0xcdc47cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x560u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x46390e; continue; }
  pc = 0x4638f2; continue;
 }
 0x4638f2 => {
  { let v = 0x4f4074u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x4638ff); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x463902; continue;
 }
 0x463902 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x560u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46390e => {
  { let v: u32 = cpu.r32(0xd3cf84u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x463902; continue; }
  pc = 0x46391a; continue;
 }
 0x46391a => {
  { let v: u32 = cpu.r32(0xd3e464u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x463902; continue; }
  pc = 0x463927; continue;
 }
 0x463927 => {
  { let v: u32 = cpu.r32(0x570u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 12u32); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 22u32); cpu.edx = v; }
  { let v: u32 = cpu.eax & 0x3ffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd1f3ccu32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x463950); f_00463670(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x463902; continue; }
  pc = 0x463957; continue;
 }
 0x463957 => {
  { let v: u32 = 0xa0u32; cpu.ecx = v; }
  { let v: u32 = 0xcdc378u32; cpu.esi = v; }
  { let v: u32 = 0x2ecu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0x164u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = 0xa0u32; cpu.ecx = v; }
  { let v: u32 = 0xcdc378u32; cpu.esi = v; }
  { let v: u32 = 0x6cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = 0x174u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x170u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x57cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x4639ad); f_00463210(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x463902; continue; }
  pc = 0x4639b8; continue;
 }
 0x4639b8 => {
  { let v: u32 = 0x6cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x2f4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0xcdc738u32, v); }
  cpu.push(0x4639de); f_00463050(cpu);
  { let v = cpu.rf32(0x667264u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x310u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x198u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x667268u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x1a4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x66726cu32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1a8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1a0u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x1acu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x463a5c); f_004630f0(cpu);
  { let v: u32 = 0xa4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x32cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x463a7b); f_004630f0(cpu);
  { let v: u32 = 0xc0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x70u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x348u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x463a9a); f_004630f0(cpu);
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x463ba2; continue; }
  pc = 0x463aac; continue;
 }
 0x463aac => {
  { let v: u32 = cpu.r32(0x1a0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x463ba2; continue; }
  pc = 0x463abb; continue;
 }
 0x463abb => {
  { let v: u32 = cpu.r32(0xcdbd70u32); cpu.edx = v; }
  { let v: u32 = 0xa0u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = 0x6cu32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = 0xcdc378u32; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbd70u32, v); }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0xcdbd78u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcdbd68u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcdc8dcu32); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc484u32, v); }
  { let v: u32 = cpu.r32(0xcdbd70u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdc488u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbd70u32, v); }
  cpu.push(0x463b0e); f_004628a0(cpu);
  cpu.push(0x463b13); f_00462c30(cpu);
  cpu.push(0x463b18); f_0047bdb0(cpu);
  cpu.push(0x463b1d); f_004861b0(cpu);
  { cpu.and8(cpu.r8(0xcdc788u32), 0x1u8); }
  if !cpu.zf { pc = 0x463b2b; continue; }
  pc = 0x463b26; continue;
 }
 0x463b26 => {
  cpu.push(0x463b2b); f_00480fd0(cpu);
  pc = 0x463b2b; continue;
 }
 0x463b2b => {
  cpu.push(0x463b30); f_0047b3c0(cpu);
  cpu.push(0x463b35); f_00462a40(cpu);
  cpu.push(0x463b3a); f_00463f30(cpu);
  cpu.push(0x463b3f); f_004643c0(cpu);
  { let v: u32 = cpu.r32(0xcdc8dcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcdc8e0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8d8u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x463b68); f_00463e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  cpu.push(0x463b70); f_00462060(cpu);
  { let v: u32 = cpu.r32(0xd3cf24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x463ba2; continue; }
  pc = 0x463b7c; continue;
 }
 0x463b7c => {
  cpu.push(0x463b81); f_0047aa20(cpu);
  { let v: u32 = cpu.r32(0xcdbd9cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x463b8d); f_004708b0(cpu);
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x463b94); f_004709e0(cpu);
  { let v = 0x4645f0u32; cpu.push(v); }
  let t = cpu.r32(0xcdbd00u32); cpu.push(0x463b9f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x463ba2; continue;
 }
 0x463ba2 => {
  { let v: u32 = 0xa0u32; cpu.ecx = v; }
  { let v: u32 = 0x2ecu32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = 0xcdc378u32; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x560u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00463bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463bd0); }
 let mut pc: u32 = 0x463bd0;
 loop { match pc {
 0x463bd0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xfcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x110u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x2u32); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.cf { pc = 0x463d8a; continue; }
  pc = 0x463bea; continue;
 }
 0x463bea => {
  { let v: u32 = cpu.r32(0x118u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x463d8a; continue; }
  pc = 0x463bf9; continue;
 }
 0x463bf9 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x110u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.ebx); cpu.esi = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x463c21; continue;
 }
 0x463c21 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x463c9c; continue; }
  pc = 0x463c2f; continue;
 }
 0x463c2f => {
  { cpu.sub32(cpu.esi, cpu.ecx); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if (cpu.cf || cpu.zf) { pc = 0x463c6a; continue; }
  pc = 0x463c35; continue;
 }
 0x463c35 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x463c38; continue;
 }
 0x463c38 => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x463c4f; continue; }
  pc = 0x463c40; continue;
 }
 0x463c40 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if (cpu.cf || cpu.zf) { pc = 0x463c48; continue; }
  pc = 0x463c46; continue;
 }
 0x463c46 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  pc = 0x463c48; continue;
 }
 0x463c48 => {
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x463c40; continue; }
  pc = 0x463c4f; continue;
 }
 0x463c4f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_sub(0x8u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x463c38; continue; }
  pc = 0x463c6a; continue;
 }
 0x463c6a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x463d8a; continue; }
  pc = 0x463c94; continue;
 }
 0x463c94 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  pc = 0x463c21; continue;
 }
 0x463c9c => {
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x463cbd; continue;
 }
 0x463cbd => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x463ccb; continue; }
  pc = 0x463cc3; continue;
 }
 0x463cc3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebp = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if (cpu.cf || cpu.zf) { pc = 0x463cbd; continue; }
  pc = 0x463ccb; continue;
 }
 0x463ccb => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.cf || cpu.zf) { pc = 0x463cd9; continue; }
  pc = 0x463cd1; continue;
 }
 0x463cd1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebp = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if !cpu.cf { pc = 0x463ccb; continue; }
  pc = 0x463cd9; continue;
 }
 0x463cd9 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.cf { pc = 0x463cf3; continue; }
  pc = 0x463cdd; continue;
 }
 0x463cdd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x463cbd; continue;
 }
 0x463cf3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.edx); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x463d4f; continue; }
  pc = 0x463d14; continue;
 }
 0x463d14 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.cf { pc = 0x463d40; continue; }
  pc = 0x463d1b; continue;
 }
 0x463d1b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x463d40; continue;
 }
 0x463d40 => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.cf { pc = 0x463c6a; continue; }
  pc = 0x463d48; continue;
 }
 0x463d48 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x463c21; continue;
 }
 0x463d4f => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.cf { pc = 0x463d76; continue; }
  pc = 0x463d53; continue;
 }
 0x463d53 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x463d76; continue;
 }
 0x463d76 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.cf { pc = 0x463c6a; continue; }
  pc = 0x463d81; continue;
 }
 0x463d81 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x463c21; continue;
 }
 0x463d8a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xfcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00463da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463da0); }
 let mut pc: u32 = 0x463da0;
 loop { match pc {
 0x463da0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 19u32); cpu.edx = v; }
  { let v: u32 = cpu.edx | cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx | cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc370u32); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8)), v); }
  { let v: u32 = cpu.r32(0xcdc8d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8)), v); }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc8d4u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00463e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463e00); }
 let mut pc: u32 = 0x463e00;
 loop { match pc {
 0x463e00 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 22u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd1f3ccu32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 12u32); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.edx, 0x3ffu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00463e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463e40); }
 let mut pc: u32 = 0x463e40;
 loop { match pc {
 0x463e40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = 0x10000u32; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x463e53; continue; }
  pc = 0x463e51; continue;
 }
 0x463e51 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x463e53; continue;
 }
 0x463e53 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.esp)), cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x463e5d; continue; }
  pc = 0x463e59; continue;
 }
 0x463e59 => {
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x463e5d; continue;
 }
 0x463e5d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x463e6a); f_00463bd0(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x463e7b); f_00463bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  cpu.push(0x463e83); f_0047bee0(cpu);
  { let v: u32 = cpu.r32(0xcdc47cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x463eff; continue; }
  pc = 0x463e8c; continue;
 }
 0x463e8c => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x463eff; continue; }
  pc = 0x463e92; continue;
 }
 0x463e92 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 22u32); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 12u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xd1f3ccu32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x3ffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = cpu.rf32(0x4cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d53e8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x463eff; continue; }
  pc = 0x463eba; continue;
 }
 0x463eba => {
  { let v = cpu.rf32(0x4cu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5338u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x463edb; continue; }
  pc = 0x463eca; continue;
 }
 0x463eca => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4f409cu32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc4u32); cpu.push(0x463ed8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x463edb; continue;
 }
 0x463edb => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x463ee2); f_004638e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x463ef3; continue; }
  pc = 0x463ee9; continue;
 }
 0x463ee9 => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x463e92; continue; }
  pc = 0x463ef1; continue;
 }
 0x463ef1 => {
  pc = 0x463eff; continue;
 }
 0x463ef3 => {
  { let v: u32 = cpu.r32(0xd3e478u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x463f1c; continue; }
  pc = 0x463eff; continue;
 }
 0x463eff => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x463f0a); f_0047aaf0(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x463f19); f_0047ab70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x463f1c; continue;
 }
 0x463f1c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00463f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463f30); }
 let mut pc: u32 = 0x463f30;
 loop { match pc {
 0x463f30 => {
  { let v: u32 = cpu.r32(0xd3e4d0u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x464371; continue; }
  pc = 0x463f43; continue;
 }
 0x463f43 => {
  { let v: u32 = cpu.r32(0xcdc8b4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc368u32, v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x464371; continue; }
  pc = 0x463f58; continue;
 }
 0x463f58 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x463f5c; continue;
 }
 0x463f5c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8b8u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(8)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcdc1bcu32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x170u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xcdc368u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcdc47cu32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 12u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc370u32, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x463fa2; continue; }
  pc = 0x463f9a; continue;
 }
 0x463f9a => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x464353; continue; }
  pc = 0x463fa2; continue;
 }
 0x463fa2 => {
  { let v: u32 = cpu.r32(0xcdc688u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x463fb7; continue; }
  pc = 0x463fac; continue;
 }
 0x463fac => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x464353; continue; }
  pc = 0x463fb5; continue;
 }
 0x463fb5 => {
  pc = 0x463fc0; continue;
 }
 0x463fb7 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x464353; continue; }
  pc = 0x463fc0; continue;
 }
 0x463fc0 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x463fd1; continue; }
  pc = 0x463fc4; continue;
 }
 0x463fc4 => {
  { cpu.and32(cpu.eax, 0xc00000u32); }
  if cpu.zf { pc = 0x464353; continue; }
  pc = 0x463fcf; continue;
 }
 0x463fcf => {
  pc = 0x463fdc; continue;
 }
 0x463fd1 => {
  { cpu.and32(cpu.eax, 0x400000u32); }
  if !cpu.zf { pc = 0x464353; continue; }
  pc = 0x463fdc; continue;
 }
 0x463fdc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x464343; continue; }
  pc = 0x463fe7; continue;
 }
 0x463fe7 => {
  pc = cpu.r32(0x464378u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x463fee => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x463ffa; continue; }
  pc = 0x463ff2; continue;
 }
 0x463ff2 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x464353; continue; }
  pc = 0x463ffa; continue;
 }
 0x463ffa => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x464006); f_00479bc0(cpu);
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0xcdc788u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x46408d; continue; }
  pc = 0x464027; continue;
 }
 0x464027 => {
  { let v: u32 = cpu.r32(0xcdc688u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46408d; continue; }
  pc = 0x464030; continue;
 }
 0x464030 => {
  { let v: u32 = cpu.r32(0xcdbd80u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46408d; continue; }
  pc = 0x464044; continue;
 }
 0x464044 => {
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x60u32); cpu.edi = v; }
  pc = 0x46404d; continue;
 }
 0x46404d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x464055; continue;
 }
 0x464055 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x464080; continue; }
  pc = 0x464065; continue;
 }
 0x464065 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x464080; continue; }
  pc = 0x464074; continue;
 }
 0x464074 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x464055; continue; }
  pc = 0x464080; continue;
 }
 0x464080 => {
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x4640ad; continue; }
  pc = 0x464085; continue;
 }
 0x464085 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x5cu32); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x46404d; continue; }
  pc = 0x46408d; continue;
 }
 0x46408d => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x46408f; continue;
 }
 0x46408f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 19u32); cpu.edx = v; }
  { let v: u32 = cpu.edx | cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  pc = 0x464310; continue;
 }
 0x4640ad => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x46408f; continue;
 }
 0x4640b1 => {
  { let v = 0x4f4100u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc4u32); cpu.push(0x4640be); cpu.call(t);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4640c7); f_004740e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc374u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4641b7; continue; }
  pc = 0x4640d7; continue;
 }
 0x4640d7 => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4640e3); f_00479bc0(cpu);
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0xcdc788u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x46416a; continue; }
  pc = 0x4640fd; continue;
 }
 0x4640fd => {
  { let v: u32 = cpu.r32(0xcdc688u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46416a; continue; }
  pc = 0x464106; continue;
 }
 0x464106 => {
  { let v: u32 = cpu.r32(0xcdbd80u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46416a; continue; }
  pc = 0x46411e; continue;
 }
 0x46411e => {
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x60u32); cpu.ebp = v; }
  pc = 0x464127; continue;
 }
 0x464127 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  pc = 0x46412e; continue;
 }
 0x46412e => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x464159; continue; }
  pc = 0x46413e; continue;
 }
 0x46413e => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x464159; continue; }
  pc = 0x46414d; continue;
 }
 0x46414d => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x46412e; continue; }
  pc = 0x464159; continue;
 }
 0x464159 => {
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x4641b3; continue; }
  pc = 0x46415e; continue;
 }
 0x46415e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x5cu32); cpu.ebp = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x464127; continue; }
  pc = 0x46416a; continue;
 }
 0x46416a => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x46416c; continue;
 }
 0x46416c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 19u32); cpu.edx = v; }
  { let v: u32 = cpu.edx | cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc370u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx | cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8)), v); }
  { let v: u32 = cpu.r32(0xcdc8d8u32); cpu.edx = v; }
  { let v: u32 = 0x4f4018u32; cpu.w32(0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(8)), v); }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcdc8d4u32, v); }
  pc = 0x4641bd; continue;
 }
 0x4641b3 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x46416c; continue;
 }
 0x4641b7 => {
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.ebx = v; }
  pc = 0x4641bd; continue;
 }
 0x4641bd => {
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0xcdc788u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x464245; continue; }
  pc = 0x4641d7; continue;
 }
 0x4641d7 => {
  { let v: u32 = cpu.r32(0xcdc688u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x464245; continue; }
  pc = 0x4641e0; continue;
 }
 0x4641e0 => {
  { let v: u32 = cpu.r32(0xcdbd80u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x464245; continue; }
  pc = 0x4641f8; continue;
 }
 0x4641f8 => {
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x60u32); cpu.edi = v; }
  pc = 0x464201; continue;
 }
 0x464201 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x464209; continue;
 }
 0x464209 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x464234; continue; }
  pc = 0x464219; continue;
 }
 0x464219 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x464234; continue; }
  pc = 0x464228; continue;
 }
 0x464228 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x464209; continue; }
  pc = 0x464234; continue;
 }
 0x464234 => {
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x46426b; continue; }
  pc = 0x464239; continue;
 }
 0x464239 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x5cu32); cpu.edi = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x464201; continue; }
  pc = 0x464245; continue;
 }
 0x464245 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x464247; continue;
 }
 0x464247 => {
  { let v: u32 = cpu.r32(0xcdc374u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx & 0xffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 19u32); cpu.edx = v; }
  { let v: u32 = cpu.edx | cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  pc = 0x464310; continue;
 }
 0x46426b => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  pc = 0x464247; continue;
 }
 0x46426f => {
  { let v = 0xcdc608u32; cpu.push(v); }
  { let v = 0xcdc378u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46427f); f_004626a0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x464288); f_004740e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc374u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4642fa; continue; }
  pc = 0x464294; continue;
 }
 0x464294 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46433c; continue; }
  pc = 0x4642a0; continue;
 }
 0x4642a0 => {
  pc = cpu.r32(0x464398u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x4642a7 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4642ad); f_00486c50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x464353; continue;
 }
 0x4642b5 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4642bb); f_0048a820(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x464353; continue;
 }
 0x4642c3 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4642c9); f_00485d40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x464353; continue;
 }
 0x4642d1 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4642d7); f_00489b40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x464353; continue;
 }
 0x4642dc => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.edi)), 0x1u8); }
  if cpu.zf { pc = 0x4642eb; continue; }
  pc = 0x4642e2; continue;
 }
 0x4642e2 => {
  { let v: u32 = cpu.r32(0xcdc47cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x464353; continue; }
  pc = 0x4642eb; continue;
 }
 0x4642eb => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4642f7); f_00479bc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x4642fa; continue;
 }
 0x4642fa => {
  { let v: u32 = cpu.r32(0xcdbda4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 22u32); cpu.edx = v; }
  pc = 0x464310; continue;
 }
 0x464310 => {
  { let v: u32 = cpu.r32(0xcdc370u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx | cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8)), v); }
  { let v: u32 = cpu.r32(0xcdc8d8u32); cpu.edx = v; }
  { let v: u32 = 0x4f4018u32; cpu.w32(0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(8)), v); }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc8d4u32, v); }
  pc = 0x464353; continue;
 }
 0x46433c => {
  { let v = 0x4f40dcu32; cpu.push(v); }
  pc = 0x464348; continue;
 }
 0x464343 => {
  { let v = 0x4f40bcu32; cpu.push(v); }
  pc = 0x464348; continue;
 }
 0x464348 => {
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0xcdbcc4u32); cpu.push(0x464350); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x464353; continue;
 }
 0x464353 => {
  { let v: u32 = cpu.r32(0xcdc368u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcdc8b4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc368u32, v); }
  if (cpu.sf != cpu.of) { pc = 0x463f5c; continue; }
  pc = 0x46436d; continue;
 }
 0x46436d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x464371; continue;
 }
 0x464371 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004643c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4643c0); }
 let mut pc: u32 = 0x4643c0;
 loop { match pc {
 0x4643c0 => {
  { let v: u32 = cpu.r32(0xd3cf68u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4645db; continue; }
  pc = 0x4643d3; continue;
 }
 0x4643d3 => {
  { let v: u32 = cpu.r32(0xcdc8bcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc36cu32, v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4645db; continue; }
  pc = 0x4643e8; continue;
 }
 0x4643e8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x4643ec; continue;
 }
 0x4643ec => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8c0u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x464416; continue; }
  pc = 0x464408; continue;
 }
 0x464408 => {
  { let v: u32 = cpu.r32(0xcdc47cu32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4645c3; continue; }
  pc = 0x464416; continue;
 }
 0x464416 => {
  { let v: u32 = cpu.r32(0xcdc688u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x46442b; continue; }
  pc = 0x464420; continue;
 }
 0x464420 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x4645c3; continue; }
  pc = 0x464429; continue;
 }
 0x464429 => {
  pc = 0x464434; continue;
 }
 0x46442b => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x4645c3; continue; }
  pc = 0x464434; continue;
 }
 0x464434 => {
  { let v: u32 = cpu.r32(0xcdc47cu32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x46444b; continue; }
  pc = 0x46443e; continue;
 }
 0x46443e => {
  { cpu.and32(cpu.eax, 0xc00000u32); }
  if cpu.zf { pc = 0x4645c3; continue; }
  pc = 0x464449; continue;
 }
 0x464449 => {
  pc = 0x464456; continue;
 }
 0x46444b => {
  { cpu.and32(cpu.eax, 0x400000u32); }
  if !cpu.zf { pc = 0x4645c3; continue; }
  pc = 0x464456; continue;
 }
 0x464456 => {
  { let v: u32 = 0x3feu32; cpu.w32(0xcdc368u32, v); }
  { let v: u32 = 0x3fe000u32; cpu.w32(0xcdc370u32, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x464473); f_004740e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc374u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4645bd; continue; }
  pc = 0x464483; continue;
 }
 0x464483 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4645bd; continue; }
  pc = 0x46448e; continue;
 }
 0x46448e => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { cpu.and8(cpu.r8(0xcdc788u32), 0x1u8); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x464514; continue; }
  pc = 0x4644a3; continue;
 }
 0x4644a3 => {
  { let v: u32 = cpu.r32(0xcdc688u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x464514; continue; }
  pc = 0x4644ac; continue;
 }
 0x4644ac => {
  { let v: u32 = cpu.r32(0xcdbd80u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x464514; continue; }
  pc = 0x4644c4; continue;
 }
 0x4644c4 => {
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x60u32); cpu.edi = v; }
  pc = 0x4644cd; continue;
 }
 0x4644cd => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x4644d4; continue;
 }
 0x4644d4 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x4644ff; continue; }
  pc = 0x4644e4; continue;
 }
 0x4644e4 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x4644ff; continue; }
  pc = 0x4644f3; continue;
 }
 0x4644f3 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x4644d4; continue; }
  pc = 0x4644ff; continue;
 }
 0x4644ff => {
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x4645df; continue; }
  pc = 0x464508; continue;
 }
 0x464508 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x5cu32); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4644cd; continue; }
  pc = 0x464514; continue;
 }
 0x464514 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x464516; continue;
 }
 0x464516 => {
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcdc374u32); cpu.edx = v; }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcdc374u32); cpu.eax = v; }
  { let v = cpu.st(0) - cpu.rf32(0xcdc754u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xcdc758u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xcdc75cu32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcdc8dcu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xffffu32; cpu.esi = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x4d5f08u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x464588; continue; }
  pc = 0x464580; continue;
 }
 0x464580 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4d5f08u32); cpu.fpush(v); }
  pc = 0x464588; continue;
 }
 0x464588 => {
  { let v = cpu.rf32(0x4d5f08u32); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  cpu.push(0x464595); f_004c22b8(cpu);
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8e0u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 22u32); cpu.edx = v; }
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)), v); }
  { let v: u32 = cpu.r32(0xcdc8e0u32); cpu.edx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(8)), v); }
  { let v: u32 = cpu.r32(0xcdc8dcu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc8dcu32, v); }
  pc = 0x4645bd; continue;
 }
 0x4645bd => {
  { let v: u32 = cpu.r32(0xcdc36cu32); cpu.ecx = v; }
  pc = 0x4645c3; continue;
 }
 0x4645c3 => {
  { let v: u32 = cpu.r32(0xcdc8bcu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc36cu32, v); }
  if (cpu.sf != cpu.of) { pc = 0x4643ec; continue; }
  pc = 0x4645d7; continue;
 }
 0x4645d7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x4645db; continue;
 }
 0x4645db => {
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4645df => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x464516; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004645f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4645f0); }
 let mut pc: u32 = 0x4645f0;
 loop { match pc {
 0x4645f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x122u32; cpu.push(v); }
  cpu.push(0x4645fc); f_00470ad0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.sar32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0xcdb7ecu32); cpu.push(0x46463b); cpu.call(t);
  { let v = 0x9u32; cpu.push(v); }
  let t = cpu.r32(0xcdbc54u32); cpu.push(0x464643); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x464664; continue; }
  pc = 0x46464f; continue;
 }
 0x46464f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  pc = 0x464655; continue;
 }
 0x464655 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xcdb9dcu32); cpu.push(0x46465c); cpu.call(t);
  { let v: u32 = cpu.edi.wrapping_add(0xcu32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  if !cpu.zf { pc = 0x464655; continue; }
  pc = 0x464662; continue;
 }
 0x464662 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x464664; continue;
 }
 0x464664 => {
  let t = cpu.r32(0xcdb820u32); cpu.push(0x46466a); cpu.call(t);
  { let v = 0x322u32; cpu.push(v); }
  cpu.push(0x464674); f_00470ad0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xcdb844u32); cpu.push(0x464685); cpu.call(t);
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  let t = cpu.r32(0xcdb7ecu32); cpu.push(0x46469a); cpu.call(t);
  { let v = 0x9u32; cpu.push(v); }
  let t = cpu.r32(0xcdbc54u32); cpu.push(0x4646a2); cpu.call(t);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4646b3; continue; }
  pc = 0x4646a6; continue;
 }
 0x4646a6 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0xcdb9dcu32); cpu.push(0x4646ad); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esi, 0xcu32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x4646a6; continue; }
  pc = 0x4646b3; continue;
 }
 0x4646b3 => {
  let t = cpu.r32(0xcdb820u32); cpu.push(0x4646b9); cpu.call(t);
  { let v = 0x3ff00000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0xcdb844u32); cpu.push(0x4646ca); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004646d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4646d0); }
 let mut pc: u32 = 0x4646d0;
 loop { match pc {
 0x4646d0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x130u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4647d4; continue; }
  pc = 0x4646e3; continue;
 }
 0x4646e3 => {
  { let v: u32 = cpu.r32(0x134u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4647d4; continue; }
  pc = 0x4646f1; continue;
 }
 0x4646f1 => {
  { let v: u32 = cpu.r32(0xcdbd70u32); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = 0xa0u32; cpu.ecx = v; }
  { let v: u32 = 0xcdc378u32; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbd70u32, v); }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0xcdbd68u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcdbd78u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcdc8dcu32); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdc488u32, v); }
  { let v: u32 = cpu.r32(0xcdbd70u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdc484u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbd70u32, v); }
  cpu.push(0x46473f); f_004628a0(cpu);
  cpu.push(0x464744); f_00462c30(cpu);
  cpu.push(0x464749); f_0047bdb0(cpu);
  cpu.push(0x46474e); f_004861b0(cpu);
  { cpu.and8(cpu.r8(0xcdc788u32), 0x1u8); }
  if !cpu.zf { pc = 0x46475c; continue; }
  pc = 0x464757; continue;
 }
 0x464757 => {
  cpu.push(0x46475c); f_00480fd0(cpu);
  pc = 0x46475c; continue;
 }
 0x46475c => {
  cpu.push(0x464761); f_0047b3c0(cpu);
  cpu.push(0x464766); f_00462a40(cpu);
  cpu.push(0x46476b); f_00463f30(cpu);
  cpu.push(0x464770); f_004643c0(cpu);
  { let v: u32 = cpu.r32(0xcdc8dcu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdc8e0u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edi); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdc8d4u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcdc8d8u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x464799); f_00463e40(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  cpu.push(0x4647a1); f_00462060(cpu);
  { let v: u32 = cpu.r32(0xd3cf24u32); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4647d4; continue; }
  pc = 0x4647af; continue;
 }
 0x4647af => {
  cpu.push(0x4647b4); f_0047aa20(cpu);
  { let v: u32 = cpu.r32(0xcdbd9cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4647bf); f_004708b0(cpu);
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x4647c6); f_004709e0(cpu);
  { let v = 0x4645f0u32; cpu.push(v); }
  let t = cpu.r32(0xcdbd00u32); cpu.push(0x4647d1); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x4647d4; continue;
 }
 0x4647d4 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004647e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4647e0); }
 let mut pc: u32 = 0x4647e0;
 loop { match pc {
 0x4647e0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x4f4170u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x4647ef); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x464816; continue; }
  pc = 0x4647fb; continue;
 }
 0x4647fb => {
  { let v = 0x4f4154u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x464807); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d50a4u32); cpu.push(0x464816); cpu.call(t);
  pc = 0x464816; continue;
 }
 0x464816 => {
  { let v: u32 = cpu.esi; cpu.w32(0xcdad4cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9e4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb890u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb86cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8f0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc54u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9a0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb0cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba70u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb48u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9d8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba60u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb888u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb94u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8ccu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb73cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8ecu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb3cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb58u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc68u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb64u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbcb4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7ecu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc9cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb804u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc34u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb80cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb14u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb20u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb744u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb1cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb720u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb30u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb85cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7e8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc98u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7f8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc3cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb800u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc28u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb808u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc44u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb810u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb24u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb34u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb850u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb28u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb840u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb10u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7bcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba48u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb878u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba18u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba5cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7ccu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7d4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbac4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbac0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb8cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc58u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbaf0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7e4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbcbcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb844u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc18u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbaf4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb88u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb38u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7c0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb764u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba6cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb99cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb94cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7c4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbc4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb820u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb794u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb60u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb95cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb54u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb928u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb50u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb908u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb40u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb944u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc04u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc00u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb814u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb818u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb84cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc1cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbad4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb5cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba9cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb44u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbaa4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb70u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb748u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb714u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba20u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba68u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbfcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba14u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8f8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb834u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb874u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb990u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba04u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb74cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb77cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb760u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb924u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb90cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbaccu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc4cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb2cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba58u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb734u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba94u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba64u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba4cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb894u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb88cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb880u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb848u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb78u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb7cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb980u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb970u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc14u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb830u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8fcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbaa8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8e0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbab0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb948u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbaacu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb950u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbab8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb938u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb914u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9c0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb80u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb74u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbbcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb87cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb6cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb708u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbaa0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb70cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba74u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba28u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb90u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba24u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb9cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc64u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8a4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb704u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb780u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb858u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb854u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8dcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb68u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb96cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb910u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb920u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb92cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba44u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba3cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba38u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba34u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbf0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8acu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbe8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb898u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8b4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba40u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba10u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb89cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbb4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb838u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbacu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb824u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbc0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb82cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc8cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb81cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbca8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7b4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9b4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb918u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc40u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb724u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7a4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb738u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc2cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc24u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc30u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc38u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbae4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba80u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb91cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8c4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc0cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbae0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb83cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbadcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7d8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc60u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba54u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb778u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8b0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb93cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb958u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb78cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb954u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb798u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb964u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7a0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8c0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb728u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb968u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb79cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb960u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7a8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb978u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb754u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8c8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb740u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb97cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb750u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb974u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb75cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb984u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb774u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8d4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb700u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7acu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb758u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7b0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb710u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7b8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb718u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7dcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb790u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7d0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb76cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba50u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb730u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb72cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb868u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb870u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb98u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb828u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbb0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8d0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8a0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8f4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbcacu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba1cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbcb8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9ecu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc88u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba08u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc6cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb994u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbcb0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba00u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc90u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9c4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbca0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9d4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc7cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb08u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc84u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9ccu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbca4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9a8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc74u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9bcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc50u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbad8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc94u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9acu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc78u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb98cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc80u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9a4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc5cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbabcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb930u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb768u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbecu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb770u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbba8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb71cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbae8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb788u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbab4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb784u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbac8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb900u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb904u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9f8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7c8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9fcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7e0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba90u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba98u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9e0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9e8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc08u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba0cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc10u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9f4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbd8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9d0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbe4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb988u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbd4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9f0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbe0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9dcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbccu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9b0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbba4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbafcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbc8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9c8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbd0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb9b8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbf8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb998u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbba0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbad0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb7f4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba8cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbaecu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8a8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8b8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbb8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb934u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb860u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb00u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8bcu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba78u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc48u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8d8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbc20u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbbf4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb04u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb18u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba7cu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8e8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdba30u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb940u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdb8e4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcdbb84u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00465080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x465080); }
 let mut pc: u32 = 0x465080;
 loop { match pc {
 0x465080 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x800u32); cpu.esp = v; }
  { let v: u32 = 0x400u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x4d51acu32); cpu.push(0x46509c); cpu.call(t);
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x4f5658u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x4650aa); cpu.call(t);
  { let v: u32 = cpu.r32(0x818u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = 0x4f5650u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4650bc); f_004c2950(cpu);
  { let v: u32 = cpu.r32(0x4d5088u32); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4650ef; continue; }
  pc = 0x4650c9; continue;
 }
 0x4650c9 => {
  { let v = 0x4f5648u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x4650d0); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4650ef; continue; }
  pc = 0x4650d4; continue;
 }
 0x4650d4 => {
  { let v = 0x4f5604u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x4650e0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x800u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4650ef => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x21u8); }
  if cpu.zf { pc = 0x465116; continue; }
  pc = 0x4650f4; continue;
 }
 0x4650f4 => {
  { let v: u32 = 0x40cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4f1140u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = 0x400u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x465111); f_0043de20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x465129; continue;
 }
 0x465116 => {
  { let v = 0x400u32; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x465126); f_0043dd10(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x465129; continue;
 }
 0x465129 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4f55dcu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x46513a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x465140); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdad4cu32, v); }
  if !cpu.zf { pc = 0x465164; continue; }
  pc = 0x465149; continue;
 }
 0x465149 => {
  { let v = 0x4f2208u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x465155); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x800u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x465164 => {
  { let v = 0x4f55d0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xcdbcc0u32); cpu.push(0x465170); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4d5084u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4f55c8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465187); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e284u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9e4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f55bcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46519e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f55a4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d880u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb890u32, v); }
  let t = cpu.esi; cpu.push(0x4651b6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5594u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaf8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb86cu32, v); }
  let t = cpu.esi; cpu.push(0x4651ce); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e338u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8f0u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f558cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4651e5); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f557cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d778u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc54u32, v); }
  let t = cpu.esi; cpu.push(0x4651fd); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5570u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d878u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9a0u32, v); }
  let t = cpu.esi; cpu.push(0x465215); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e274u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb0cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5564u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46522c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5558u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d88cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba70u32, v); }
  let t = cpu.esi; cpu.push(0x465244); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f554cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1d8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb48u32, v); }
  let t = cpu.esi; cpu.push(0x46525c); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d898u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9d8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5544u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465273); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5534u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e300u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba60u32, v); }
  let t = cpu.esi; cpu.push(0x46528b); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5524u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6a4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb888u32, v); }
  let t = cpu.esi; cpu.push(0x4652a3); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d8b8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb94u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5514u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4652ba); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5504u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d73cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8ccu32, v); }
  let t = cpu.esi; cpu.push(0x4652d2); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f54f4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e280u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb73cu32, v); }
  let t = cpu.esi; cpu.push(0x4652ea); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2d0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8ecu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f54e8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465301); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f54dcu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d67cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb3cu32, v); }
  let t = cpu.esi; cpu.push(0x465319); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f54d0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e198u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb58u32, v); }
  let t = cpu.esi; cpu.push(0x465331); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e37cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc68u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f54c4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465348); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f54b8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1b4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb64u32, v); }
  let t = cpu.esi; cpu.push(0x465360); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f54acu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e358u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbcb4u32, v); }
  let t = cpu.esi; cpu.push(0x465378); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e1b0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7ecu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f54a0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46538f); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5494u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e364u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc9cu32, v); }
  let t = cpu.esi; cpu.push(0x4653a7); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5488u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1e4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb804u32, v); }
  let t = cpu.esi; cpu.push(0x4653bf); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2c8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc34u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f547cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4653d6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e1dcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb80cu32, v); }
  { let v = 0x4f5470u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4653ee); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5464u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e308u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb14u32, v); }
  let t = cpu.esi; cpu.push(0x465406); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2fcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb20u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5458u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46541d); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f544cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d770u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb744u32, v); }
  let t = cpu.esi; cpu.push(0x465435); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5440u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e304u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb1cu32, v); }
  let t = cpu.esi; cpu.push(0x46544d); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d738u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb720u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5434u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465464); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5428u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2f4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb30u32, v); }
  let t = cpu.esi; cpu.push(0x46547c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f541cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d724u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb85cu32, v); }
  let t = cpu.esi; cpu.push(0x465494); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e1acu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7e8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5410u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4654ab); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5404u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e360u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc98u32, v); }
  let t = cpu.esi; cpu.push(0x4654c3); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f53f8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1f0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7f8u32, v); }
  let t = cpu.esi; cpu.push(0x4654db); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2c4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc3cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f53ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4654f2); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f53e0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1ecu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb800u32, v); }
  let t = cpu.esi; cpu.push(0x46550a); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f53d4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2dcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc28u32, v); }
  let t = cpu.esi; cpu.push(0x465522); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e1f4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb808u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f53c8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465539); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f53bcu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2acu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc44u32, v); }
  let t = cpu.esi; cpu.push(0x465551); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f53b0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e180u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb810u32, v); }
  let t = cpu.esi; cpu.push(0x465569); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e270u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb24u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f53a4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465580); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5398u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2f0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb34u32, v); }
  let t = cpu.esi; cpu.push(0x465598); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f538cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d720u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb850u32, v); }
  let t = cpu.esi; cpu.push(0x4655b0); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2f8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb28u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5380u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4655c7); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5374u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d70cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb840u32, v); }
  let t = cpu.esi; cpu.push(0x4655df); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5368u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e278u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb10u32, v); }
  let t = cpu.esi; cpu.push(0x4655f7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d6e8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7bcu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f535cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46560e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f534cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e220u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba48u32, v); }
  let t = cpu.esi; cpu.push(0x465626); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f533cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d77cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb878u32, v); }
  let t = cpu.esi; cpu.push(0x46563e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d79cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba18u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f532cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465655); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d7f0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba5cu32, v); }
  { let v = 0x4f5318u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46566d); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5304u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e29cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7ccu32, v); }
  let t = cpu.esi; cpu.push(0x465685); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e290u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7d4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f52f0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46569c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f52dcu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e238u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbac4u32, v); }
  let t = cpu.esi; cpu.push(0x4656b4); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f52d0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e214u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbac0u32, v); }
  let t = cpu.esi; cpu.push(0x4656cc); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e28cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb8cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f52c0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4656e3); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f52acu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d860u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc58u32, v); }
  let t = cpu.esi; cpu.push(0x4656fb); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f52a0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e288u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaf0u32, v); }
  let t = cpu.esi; cpu.push(0x465713); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d6a0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7e4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5294u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46572a); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5284u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2e0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbcbcu32, v); }
  let t = cpu.esi; cpu.push(0x465742); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5278u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd2cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb844u32, v); }
  let t = cpu.esi; cpu.push(0x46575a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d764u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc18u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5260u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465771); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5250u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2ecu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaf4u32, v); }
  let t = cpu.esi; cpu.push(0x465789); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5240u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7a0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb88u32, v); }
  let t = cpu.esi; cpu.push(0x4657a1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d7ccu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb38u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5230u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4657b8); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5220u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e318u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7c0u32, v); }
  let t = cpu.esi; cpu.push(0x4657d0); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5214u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd00u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb764u32, v); }
  let t = cpu.esi; cpu.push(0x4657e8); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d69cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba6cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5200u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4657ff); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f51f4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e35cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb99cu32, v); }
  let t = cpu.esi; cpu.push(0x465817); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f51e8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d72cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb94cu32, v); }
  let t = cpu.esi; cpu.push(0x46582f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d768u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7c4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f51d4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465846); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f51ccu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d844u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbc4u32, v); }
  let t = cpu.esi; cpu.push(0x46585e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f51c0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d850u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb820u32, v); }
  let t = cpu.esi; cpu.push(0x465876); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e234u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb794u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f51b0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46588d); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f51a0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6b4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb60u32, v); }
  let t = cpu.esi; cpu.push(0x4658a5); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5190u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d74cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb95cu32, v); }
  let t = cpu.esi; cpu.push(0x4658bd); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d874u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb54u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5180u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4658d4); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d734u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb928u32, v); }
  { let v = 0x4f5170u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4658ec); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5160u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d870u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb50u32, v); }
  let t = cpu.esi; cpu.push(0x465904); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d760u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb908u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5150u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46591b); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5140u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d868u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb40u32, v); }
  let t = cpu.esi; cpu.push(0x465933); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5134u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d754u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb944u32, v); }
  let t = cpu.esi; cpu.push(0x46594b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2ccu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc04u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5128u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465962); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5118u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2d8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc00u32, v); }
  let t = cpu.esi; cpu.push(0x46597a); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5108u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d8a8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb814u32, v); }
  let t = cpu.esi; cpu.push(0x465992); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d8a0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb818u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f50f4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4659a9); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f50e8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7acu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb84cu32, v); }
  let t = cpu.esi; cpu.push(0x4659c1); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f50e0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e34cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc1cu32, v); }
  let t = cpu.esi; cpu.push(0x4659d9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d68cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbad4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f50d8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4659f0); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f50d0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e36cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb5cu32, v); }
  let t = cpu.esi; cpu.push(0x465a08); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f50c8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2d4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba9cu32, v); }
  let t = cpu.esi; cpu.push(0x465a20); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e370u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb44u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f50c0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465a37); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f50b4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e374u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaa4u32, v); }
  let t = cpu.esi; cpu.push(0x465a4f); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f50a8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d748u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb70u32, v); }
  let t = cpu.esi; cpu.push(0x465a67); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dcccu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb748u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f509cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465a7e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f508cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb884u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb714u32, v); }
  let t = cpu.esi; cpu.push(0x465a96); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f507cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd34u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba20u32, v); }
  let t = cpu.esi; cpu.push(0x465aae); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d790u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba68u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f506cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465ac5); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f505cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd3cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbfcu32, v); }
  let t = cpu.esi; cpu.push(0x465add); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5050u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e204u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba14u32, v); }
  let t = cpu.esi; cpu.push(0x465af5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbdcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8f8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5044u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465b0c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f5034u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dcf8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb834u32, v); }
  let t = cpu.esi; cpu.push(0x465b24); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f5024u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e320u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb874u32, v); }
  let t = cpu.esi; cpu.push(0x465b3c); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e21cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb990u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f5014u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465b53); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e224u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba04u32, v); }
  { let v = 0x4f5008u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465b6b); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4ffcu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d668u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb74cu32, v); }
  let t = cpu.esi; cpu.push(0x465b83); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d6a8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb77cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4ff0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465b9a); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4fe0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6c0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb760u32, v); }
  let t = cpu.esi; cpu.push(0x465bb2); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4fd0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2b4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb924u32, v); }
  let t = cpu.esi; cpu.push(0x465bca); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2e4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb90cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4fc0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465be1); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4facu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e378u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaccu32, v); }
  let t = cpu.esi; cpu.push(0x465bf9); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4f98u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1d0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc4cu32, v); }
  let t = cpu.esi; cpu.push(0x465c11); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e190u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb2cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4f88u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465c28); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4f74u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2c0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba58u32, v); }
  let t = cpu.esi; cpu.push(0x465c40); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4f68u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2b0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb734u32, v); }
  let t = cpu.esi; cpu.push(0x465c58); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc70u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba94u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4f58u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465c6f); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4f48u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d784u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba64u32, v); }
  let t = cpu.esi; cpu.push(0x465c87); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4f38u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d788u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba4cu32, v); }
  let t = cpu.esi; cpu.push(0x465c9f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e24cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb894u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4f28u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465cb6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4f18u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e228u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb88cu32, v); }
  let t = cpu.esi; cpu.push(0x465cce); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4f08u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e22cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb880u32, v); }
  let t = cpu.esi; cpu.push(0x465ce6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dd30u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb848u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4ef0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465cfd); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4ed8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d81cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb78u32, v); }
  let t = cpu.esi; cpu.push(0x465d15); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4ec4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d820u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb7cu32, v); }
  let t = cpu.esi; cpu.push(0x465d2d); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d670u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb980u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4eb0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465d44); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4ea8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d680u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb970u32, v); }
  let t = cpu.esi; cpu.push(0x465d5c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4e9cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6b0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc14u32, v); }
  let t = cpu.esi; cpu.push(0x465d74); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e244u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb830u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4e8cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465d8b); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4e80u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7a8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8fcu32, v); }
  let t = cpu.esi; cpu.push(0x465da3); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4e74u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e20cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaa8u32, v); }
  let t = cpu.esi; cpu.push(0x465dbb); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2bcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8e0u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4e68u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465dd2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e210u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbab0u32, v); }
  { let v = 0x4f4e5cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465dea); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4e50u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d704u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb948u32, v); }
  let t = cpu.esi; cpu.push(0x465e02); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e1fcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaacu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4e44u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465e19); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4e38u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6f4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb950u32, v); }
  let t = cpu.esi; cpu.push(0x465e31); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4e2cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e248u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbab8u32, v); }
  let t = cpu.esi; cpu.push(0x465e49); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d6d8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb938u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4e20u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465e60); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4e14u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6d4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb914u32, v); }
  let t = cpu.esi; cpu.push(0x465e78); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4e08u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e27cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9c0u32, v); }
  let t = cpu.esi; cpu.push(0x465e90); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e1c0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb80u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4df4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465ea7); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4de8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd38u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb74u32, v); }
  let t = cpu.esi; cpu.push(0x465ebf); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4ddcu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb864u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbbcu32, v); }
  let t = cpu.esi; cpu.push(0x465ed7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdba2cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb87cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4dd0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465eee); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4dc0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba88u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb6cu32, v); }
  let t = cpu.esi; cpu.push(0x465f06); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4db0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e340u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb708u32, v); }
  let t = cpu.esi; cpu.push(0x465f1e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2e8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaa0u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4da0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465f35); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4d90u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e348u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb70cu32, v); }
  let t = cpu.esi; cpu.push(0x465f4d); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4d84u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2a8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba74u32, v); }
  let t = cpu.esi; cpu.push(0x465f65); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e268u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba28u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4d78u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465f7c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4d6cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d8bcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb90u32, v); }
  let t = cpu.esi; cpu.push(0x465f94); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4d60u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e258u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba24u32, v); }
  let t = cpu.esi; cpu.push(0x465fac); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d8c8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb9cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4d50u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x465fc3); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4d44u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd24u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc64u32, v); }
  let t = cpu.esi; cpu.push(0x465fdb); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4d38u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d75cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8a4u32, v); }
  let t = cpu.esi; cpu.push(0x465ff3); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d740u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb704u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4d28u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46600a); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4d18u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1b8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb780u32, v); }
  let t = cpu.esi; cpu.push(0x466022); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4d08u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d8b0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb858u32, v); }
  let t = cpu.esi; cpu.push(0x46603a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d8a4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb854u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4cfcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466051); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d718u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8dcu32, v); }
  { let v = 0x4f4cf0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466069); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4ce8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e158u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb68u32, v); }
  let t = cpu.esi; cpu.push(0x466081); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e294u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb96cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4ce0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466098); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4cd8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e298u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb910u32, v); }
  let t = cpu.esi; cpu.push(0x4660b0); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4cd0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e2a0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb920u32, v); }
  let t = cpu.esi; cpu.push(0x4660c8); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2a4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb92cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4cc4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4660df); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4cb8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d8b4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba44u32, v); }
  let t = cpu.esi; cpu.push(0x4660f7); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4cacu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d8acu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba3cu32, v); }
  let t = cpu.esi; cpu.push(0x46610f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d89cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba38u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4ca0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466126); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4c94u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d894u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba34u32, v); }
  let t = cpu.esi; cpu.push(0x46613e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4c84u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d888u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbf0u32, v); }
  let t = cpu.esi; cpu.push(0x466156); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d774u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8acu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4c78u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46616d); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4c68u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d884u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbe8u32, v); }
  let t = cpu.esi; cpu.push(0x466185); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4c58u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d76cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb898u32, v); }
  let t = cpu.esi; cpu.push(0x46619d); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dcfcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8b4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4c48u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4661b4); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4c38u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e19cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba40u32, v); }
  let t = cpu.esi; cpu.push(0x4661cc); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4c2cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1a8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba10u32, v); }
  let t = cpu.esi; cpu.push(0x4661e4); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d744u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb89cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4c20u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4661fb); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4c14u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e16cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbb4u32, v); }
  let t = cpu.esi; cpu.push(0x466213); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4c08u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd10u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb838u32, v); }
  let t = cpu.esi; cpu.push(0x46622b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e160u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbacu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4bfcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466242); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4bf0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd18u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb824u32, v); }
  let t = cpu.esi; cpu.push(0x46625a); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4be4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e168u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbc0u32, v); }
  let t = cpu.esi; cpu.push(0x466272); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dd0cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb82cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4bd8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466289); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4bccu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e178u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc8cu32, v); }
  let t = cpu.esi; cpu.push(0x4662a1); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4bc0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd04u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb81cu32, v); }
  let t = cpu.esi; cpu.push(0x4662b9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e150u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbca8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4bb4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4662d0); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dcecu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7b4u32, v); }
  { let v = 0x4f4ba4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4662e8); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4b9cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d8c0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9b4u32, v); }
  let t = cpu.esi; cpu.push(0x466300); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e230u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb918u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4b8cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466317); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4b7cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6dcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc40u32, v); }
  let t = cpu.esi; cpu.push(0x46632f); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4b6cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d794u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb724u32, v); }
  let t = cpu.esi; cpu.push(0x466347); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e380u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7a4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4b5cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46635e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4b4cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e314u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb738u32, v); }
  let t = cpu.esi; cpu.push(0x466376); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4b3cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e14cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc2cu32, v); }
  let t = cpu.esi; cpu.push(0x46638e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e154u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc24u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4b28u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4663a5); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4b14u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dcdcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc30u32, v); }
  let t = cpu.esi; cpu.push(0x4663bd); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4b08u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dcd4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc38u32, v); }
  let t = cpu.esi; cpu.push(0x4663d5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e2b8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbae4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4afcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4663ec); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4aecu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d78cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba80u32, v); }
  let t = cpu.esi; cpu.push(0x466404); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4adcu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d830u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb91cu32, v); }
  let t = cpu.esi; cpu.push(0x46641c); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e144u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8c4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4ac8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466433); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4abcu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d71cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc0cu32, v); }
  let t = cpu.esi; cpu.push(0x46644b); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4aa8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d840u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbae0u32, v); }
  let t = cpu.esi; cpu.push(0x466463); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d6b8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb83cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4a9cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46647a); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4a90u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d82cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbadcu32, v); }
  let t = cpu.esi; cpu.push(0x466492); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4a78u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e164u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7d8u32, v); }
  let t = cpu.esi; cpu.push(0x4664aa); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dd08u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc60u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4a68u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4664c1); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4a54u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d780u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba54u32, v); }
  let t = cpu.esi; cpu.push(0x4664d9); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4a44u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d8c4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb778u32, v); }
  let t = cpu.esi; cpu.push(0x4664f1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d728u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8b0u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4a38u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466508); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4a28u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d80cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb93cu32, v); }
  let t = cpu.esi; cpu.push(0x466520); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4a18u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dcd0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb958u32, v); }
  let t = cpu.esi; cpu.push(0x466538); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d7d4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb78cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4a08u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46654f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dce4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb954u32, v); }
  { let v = 0x4f49f8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466567); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f49e8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7f4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb798u32, v); }
  let t = cpu.esi; cpu.push(0x46657f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dcf4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb964u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f49d8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466596); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f49c8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d800u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7a0u32, v); }
  let t = cpu.esi; cpu.push(0x4665ae); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f49b8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1d4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8c0u32, v); }
  let t = cpu.esi; cpu.push(0x4665c6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d848u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb728u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f49a8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4665dd); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4998u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dce0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb968u32, v); }
  let t = cpu.esi; cpu.push(0x4665f5); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4988u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d804u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb79cu32, v); }
  let t = cpu.esi; cpu.push(0x46660d); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dcf0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb960u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4978u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466624); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4968u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d818u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7a8u32, v); }
  let t = cpu.esi; cpu.push(0x46663c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4958u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1ccu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb978u32, v); }
  let t = cpu.esi; cpu.push(0x466654); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d824u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb754u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4948u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46666b); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4938u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1e8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8c8u32, v); }
  let t = cpu.esi; cpu.push(0x466683); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4928u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d84cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb740u32, v); }
  let t = cpu.esi; cpu.push(0x46669b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dce8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb97cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4918u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4666b2); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4908u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d828u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb750u32, v); }
  let t = cpu.esi; cpu.push(0x4666ca); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f48f8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1c4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb974u32, v); }
  let t = cpu.esi; cpu.push(0x4666e2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d838u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb75cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f48e8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4666f9); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f48d8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1e0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb984u32, v); }
  let t = cpu.esi; cpu.push(0x466711); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f48c8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d83cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb774u32, v); }
  let t = cpu.esi; cpu.push(0x466729); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e1f8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8d4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f48b8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466740); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f48a8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d86cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb700u32, v); }
  let t = cpu.esi; cpu.push(0x466758); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4898u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd14u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7acu32, v); }
  let t = cpu.esi; cpu.push(0x466770); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e18cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb758u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4890u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466787); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4884u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d87cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7b0u32, v); }
  let t = cpu.esi; cpu.push(0x46679f); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f487cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6c8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb710u32, v); }
  let t = cpu.esi; cpu.push(0x4667b7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d85cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7b8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4870u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4667ce); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d714u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb718u32, v); }
  { let v = 0x4f4868u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4667e6); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f485cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d864u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7dcu32, v); }
  let t = cpu.esi; cpu.push(0x4667fe); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d700u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb790u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4854u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466815); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4848u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d890u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7d0u32, v); }
  let t = cpu.esi; cpu.push(0x46682d); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4838u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d810u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb76cu32, v); }
  let t = cpu.esi; cpu.push(0x466845); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7f0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba50u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f482cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x46685c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4820u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e26cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb730u32, v); }
  let t = cpu.esi; cpu.push(0x466874); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4814u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e264u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb72cu32, v); }
  let t = cpu.esi; cpu.push(0x46688c); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d7b0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb868u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4808u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4668a3); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f47fcu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7a4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb870u32, v); }
  let t = cpu.esi; cpu.push(0x4668bb); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f47ecu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dcd8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb98u32, v); }
  let t = cpu.esi; cpu.push(0x4668d3); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e15cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb828u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f47dcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4668ea); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f47ccu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d808u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbb0u32, v); }
  let t = cpu.esi; cpu.push(0x466902); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f47bcu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd28u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8d0u32, v); }
  let t = cpu.esi; cpu.push(0x46691a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d814u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8a0u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f47b0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466931); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f47a0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d664u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8f4u32, v); }
  let t = cpu.esi; cpu.push(0x466949); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4790u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7fcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbcacu32, v); }
  let t = cpu.esi; cpu.push(0x466961); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d698u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba1cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4780u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466978); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4770u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7f8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbcb8u32, v); }
  let t = cpu.esi; cpu.push(0x466990); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4760u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6acu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9ecu32, v); }
  let t = cpu.esi; cpu.push(0x4669a8); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d7e8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc88u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4750u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4669bf); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4740u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6c4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba08u32, v); }
  let t = cpu.esi; cpu.push(0x4669d7); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4730u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7c0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc6cu32, v); }
  let t = cpu.esi; cpu.push(0x4669ef); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d6fcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb994u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4720u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466a06); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4710u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7ecu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbcb0u32, v); }
  let t = cpu.esi; cpu.push(0x466a1e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4700u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6bcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba00u32, v); }
  let t = cpu.esi; cpu.push(0x466a36); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d7e4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc90u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f46f0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466a4d); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d660u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9c4u32, v); }
  { let v = 0x4f46e0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466a65); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f46d0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7dcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbca0u32, v); }
  let t = cpu.esi; cpu.push(0x466a7d); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d674u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9d4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f46c0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466a94); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f46b0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7b8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc7cu32, v); }
  let t = cpu.esi; cpu.push(0x466aac); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f46a0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d710u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb08u32, v); }
  let t = cpu.esi; cpu.push(0x466ac4); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d7e0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc84u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4690u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466adb); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4680u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d66cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9ccu32, v); }
  let t = cpu.esi; cpu.push(0x466af3); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4670u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7d8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbca4u32, v); }
  let t = cpu.esi; cpu.push(0x466b0b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d678u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9a8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4660u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466b22); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4650u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7c8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc74u32, v); }
  let t = cpu.esi; cpu.push(0x466b3a); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4640u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d688u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9bcu32, v); }
  let t = cpu.esi; cpu.push(0x466b52); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d7b4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc50u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4630u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466b69); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4620u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6d0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbad8u32, v); }
  let t = cpu.esi; cpu.push(0x466b81); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4610u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7d0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc94u32, v); }
  let t = cpu.esi; cpu.push(0x466b99); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d684u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9acu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4600u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466bb0); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f45f0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d7c4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc78u32, v); }
  let t = cpu.esi; cpu.push(0x466bc8); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f45e0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6f0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb98cu32, v); }
  let t = cpu.esi; cpu.push(0x466be0); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d7bcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc80u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f45d0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466bf7); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f45c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d708u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9a4u32, v); }
  let t = cpu.esi; cpu.push(0x466c0f); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f45b0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d798u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc5cu32, v); }
  let t = cpu.esi; cpu.push(0x466c27); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d6e4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbabcu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f459cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466c3e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4590u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d730u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb930u32, v); }
  let t = cpu.esi; cpu.push(0x466c56); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4584u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e218u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb768u32, v); }
  let t = cpu.esi; cpu.push(0x466c6e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e354u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbecu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4578u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466c85); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f456cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e368u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb770u32, v); }
  let t = cpu.esi; cpu.push(0x466c9d); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4560u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e30cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbba8u32, v); }
  let t = cpu.esi; cpu.push(0x466cb5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e240u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb71cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4554u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466ccc); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d750u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbae8u32, v); }
  { let v = 0x4f4548u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466ce4); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f453cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e23cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb788u32, v); }
  let t = cpu.esi; cpu.push(0x466cfc); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d6e0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbab4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4530u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466d13); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4524u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e208u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb784u32, v); }
  let t = cpu.esi; cpu.push(0x466d2b); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4514u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6ccu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbac8u32, v); }
  let t = cpu.esi; cpu.push(0x466d43); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e200u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb900u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4504u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466d5a); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f44f4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e254u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb904u32, v); }
  let t = cpu.esi; cpu.push(0x466d72); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f44e0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6ecu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9f8u32, v); }
  let t = cpu.esi; cpu.push(0x466d8a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72dd20u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7c8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f44d0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466da1); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f44bcu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d6f8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9fcu32, v); }
  let t = cpu.esi; cpu.push(0x466db9); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f44acu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd1cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7e0u32, v); }
  let t = cpu.esi; cpu.push(0x466dd1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e25cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba90u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f449cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466de8); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f448cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e260u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba98u32, v); }
  let t = cpu.esi; cpu.push(0x466e00); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f447cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d858u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9e0u32, v); }
  let t = cpu.esi; cpu.push(0x466e18); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d854u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9e8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4470u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466e2f); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4464u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d694u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc08u32, v); }
  let t = cpu.esi; cpu.push(0x466e47); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4458u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1c8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba0cu32, v); }
  let t = cpu.esi; cpu.push(0x466e5f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72d690u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc10u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f444cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466e76); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4440u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1bcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9f4u32, v); }
  let t = cpu.esi; cpu.push(0x466e8e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4434u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e334u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbd8u32, v); }
  let t = cpu.esi; cpu.push(0x466ea6); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e1a4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9d0u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4428u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466ebd); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f441cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e33cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbe4u32, v); }
  let t = cpu.esi; cpu.push(0x466ed5); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4410u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e174u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb988u32, v); }
  let t = cpu.esi; cpu.push(0x466eed); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e330u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbd4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4404u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466f04); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f43f8u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e1a0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9f0u32, v); }
  let t = cpu.esi; cpu.push(0x466f1c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f43ecu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e32cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbe0u32, v); }
  let t = cpu.esi; cpu.push(0x466f34); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e194u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9dcu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f43e0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466f4b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e324u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbccu32, v); }
  { let v = 0x4f43d4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466f63); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f43c8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e17cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9b0u32, v); }
  let t = cpu.esi; cpu.push(0x466f7b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e31cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbba4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f43bcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466f92); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f43b0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e148u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbafcu32, v); }
  let t = cpu.esi; cpu.push(0x466faa); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f43a4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e328u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbc8u32, v); }
  let t = cpu.esi; cpu.push(0x466fc2); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e188u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9c8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4398u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x466fd9); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f438cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e350u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbd0u32, v); }
  let t = cpu.esi; cpu.push(0x466ff1); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4380u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e184u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9b8u32, v); }
  let t = cpu.esi; cpu.push(0x467009); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e344u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbf8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4374u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x467020); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4368u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e170u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb998u32, v); }
  let t = cpu.esi; cpu.push(0x467038); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f435cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72e310u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbba0u32, v); }
  let t = cpu.esi; cpu.push(0x467050); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x72e140u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbad0u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f434cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x467067); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4340u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d834u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7f4u32, v); }
  let t = cpu.esi; cpu.push(0x46707f); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4330u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72d758u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba8cu32, v); }
  let t = cpu.esi; cpu.push(0x467097); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaecu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f431cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4670a9); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4304u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8a8u32, v); }
  let t = cpu.esi; cpu.push(0x4670bc); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f42f0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8b8u32, v); }
  let t = cpu.esi; cpu.push(0x4670cf); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbb8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f42d8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4670e1); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f42c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb934u32, v); }
  let t = cpu.esi; cpu.push(0x4670f4); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f42b0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb860u32, v); }
  let t = cpu.esi; cpu.push(0x467107); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb00u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4294u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x467119); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4280u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8bcu32, v); }
  let t = cpu.esi; cpu.push(0x46712c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f4270u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba78u32, v); }
  let t = cpu.esi; cpu.push(0x46713f); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc48u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4258u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x467151); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f423cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8d8u32, v); }
  let t = cpu.esi; cpu.push(0x467164); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f422cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc20u32, v); }
  let t = cpu.esi; cpu.push(0x467177); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbf4u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4218u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x467189); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4204u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb04u32, v); }
  let t = cpu.esi; cpu.push(0x46719c); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f41f0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb18u32, v); }
  let t = cpu.esi; cpu.push(0x4671af); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdba7cu32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f41d8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4671c1); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8e8u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f41c0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4671d4); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.edx = v; }
  { let v = 0x4f41acu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba30u32, v); }
  let t = cpu.esi; cpu.push(0x4671e7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xcdb940u32, v); }
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.eax = v; }
  { let v = 0x4f4198u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x4671f9); cpu.call(t);
  { let v: u32 = cpu.r32(0xcdad4cu32); cpu.ecx = v; }
  { let v = 0x4f4188u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8e4u32, v); }
  let t = cpu.esi; cpu.push(0x46720c); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3e408u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb84u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcdba84u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0xd3e44cu32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0xd3e470u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0xd3cf34u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0xd3e530u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0xd3e548u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcdb7fcu32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcdbb4cu32, v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x467250); f_00467270(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x800u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00467270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x467270); }
 let mut pc: u32 = 0x467270;
 loop { match pc {
 0x467270 => {
  { let v: u32 = cpu.r32(0x72e250u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x404u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x408u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  if cpu.zf { pc = 0x468086; continue; }
  pc = 0x46728a; continue;
 }
 0x46728a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4672c4; continue; }
  pc = 0x46728e; continue;
 }
 0x46728e => {
  { let v: u32 = cpu.r32(0xd3e408u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4df4d4u32; cpu.push(v); }
  cpu.push(0x4672a2); f_0043d610(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4f3964u32; cpu.push(v); }
  let t = cpu.r32(0xcdbce8u32); cpu.push(0x4672ae); cpu.call(t);
  { let v: u32 = cpu.r32(0xd3e408u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x468f9c; continue; }
  pc = 0x4672c2; continue;
 }
 0x4672c2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4672c4; continue;
 }
 0x4672c4 => {
  { let v: u32 = cpu.r32(0x72e250u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x468f9c; continue; }
  pc = 0x4672d2; continue;
 }
 0x4672d2 => {
  { let v: u32 = cpu.eax; cpu.w32(0x72e250u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  if cpu.zf { pc = 0x468095; continue; }
  pc = 0x4672e4; continue;
 }
 0x4672e4 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46735f; continue; }
  pc = 0x4672e8; continue;
 }
 0x4672e8 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4672f3); f_004c3187(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4672fd); f_004c3027(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x467305); f_004c2f35(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x500a98u32; cpu.push(v); }
  { let v = 0x4e5758u32; cpu.push(v); }
  let t = cpu.r32(0xcdbce4u32); cpu.push(0x467317); cpu.call(t);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x4f5688u32; cpu.push(v); }
  { let v = 0x400u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46732f); f_0043de20(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x4e4f54u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x46733e); f_004c2bea(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdad68u32, v); }
  cpu.push(0x467349); f_004c2f35(cpu);
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4df79cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x46735b); f_004c2b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x40u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x46735f; continue;
 }
 0x46735f => {
  { let v: u32 = 0x468fb0u32; cpu.w32(0xcdb9e4u32, v); }
  { let v: u32 = 0x468fe0u32; cpu.w32(0xcdb890u32, v); }
  { let v: u32 = 0x469020u32; cpu.w32(0xcdb86cu32, v); }
  { let v: u32 = 0x469050u32; cpu.w32(0xcdb8f0u32, v); }
  { let v: u32 = 0x469080u32; cpu.w32(0xcdbc54u32, v); }
  { let v: u32 = 0x469300u32; cpu.w32(0xcdb9a0u32, v); }
  { let v: u32 = 0x469330u32; cpu.w32(0xcdbb0cu32, v); }
  { let v: u32 = 0x469370u32; cpu.w32(0xcdba70u32, v); }
  { let v: u32 = 0x469660u32; cpu.w32(0xcdbb48u32, v); }
  { let v: u32 = 0x469690u32; cpu.w32(0xcdb9d8u32, v); }
  { let v: u32 = 0x4696c0u32; cpu.w32(0xcdba60u32, v); }
  { let v: u32 = 0x469770u32; cpu.w32(0xcdb888u32, v); }
  { let v: u32 = 0x4697a0u32; cpu.w32(0xcdbb94u32, v); }
  { let v: u32 = 0x4697d0u32; cpu.w32(0xcdb8ccu32, v); }
  { let v: u32 = 0x469800u32; cpu.w32(0xcdb73cu32, v); }
  { let v: u32 = 0x469830u32; cpu.w32(0xcdb8ecu32, v); }
  { let v: u32 = 0x469860u32; cpu.w32(0xcdbb3cu32, v); }
  { let v: u32 = 0x469890u32; cpu.w32(0xcdbb58u32, v); }
  { let v: u32 = 0x4698c0u32; cpu.w32(0xcdbc68u32, v); }
  { let v: u32 = 0x4698f0u32; cpu.w32(0xcdbb64u32, v); }
  { let v: u32 = 0x469930u32; cpu.w32(0xcdbcb4u32, v); }
  { let v: u32 = 0x469960u32; cpu.w32(0xcdb7ecu32, v); }
  { let v: u32 = 0x469990u32; cpu.w32(0xcdbc9cu32, v); }
  { let v: u32 = 0x4699c0u32; cpu.w32(0xcdb804u32, v); }
  { let v: u32 = 0x4699f0u32; cpu.w32(0xcdbc34u32, v); }
  { let v: u32 = 0x469a20u32; cpu.w32(0xcdb80cu32, v); }
  { let v: u32 = 0x469a50u32; cpu.w32(0xcdbb14u32, v); }
  { let v: u32 = 0x469a80u32; cpu.w32(0xcdbb20u32, v); }
  { let v: u32 = 0x469ab0u32; cpu.w32(0xcdb744u32, v); }
  { let v: u32 = 0x469ae0u32; cpu.w32(0xcdbb1cu32, v); }
  { let v: u32 = 0x469b10u32; cpu.w32(0xcdb720u32, v); }
  { let v: u32 = 0x469b40u32; cpu.w32(0xcdbb30u32, v); }
  { let v: u32 = 0x469b70u32; cpu.w32(0xcdb85cu32, v); }
  { let v: u32 = 0x469ba0u32; cpu.w32(0xcdb7e8u32, v); }
  { let v: u32 = 0x469bd0u32; cpu.w32(0xcdbc98u32, v); }
  { let v: u32 = 0x469c00u32; cpu.w32(0xcdb7f8u32, v); }
  { let v: u32 = 0x469c50u32; cpu.w32(0xcdbc3cu32, v); }
  { let v: u32 = 0x469c80u32; cpu.w32(0xcdb800u32, v); }
  { let v: u32 = 0x469ce0u32; cpu.w32(0xcdbc28u32, v); }
  { let v: u32 = 0x469d30u32; cpu.w32(0xcdb808u32, v); }
  { let v: u32 = 0x469d60u32; cpu.w32(0xcdbc44u32, v); }
  { let v: u32 = 0x469d90u32; cpu.w32(0xcdb810u32, v); }
  { let v: u32 = 0x469dc0u32; cpu.w32(0xcdbb24u32, v); }
  { let v: u32 = 0x469df0u32; cpu.w32(0xcdbb34u32, v); }
  { let v: u32 = 0x469e20u32; cpu.w32(0xcdb850u32, v); }
  { let v: u32 = 0x469e50u32; cpu.w32(0xcdbb28u32, v); }
  { let v: u32 = 0x469e80u32; cpu.w32(0xcdb840u32, v); }
  { let v: u32 = 0x469eb0u32; cpu.w32(0xcdbb10u32, v); }
  { let v: u32 = 0x469ee0u32; cpu.w32(0xcdb7bcu32, v); }
  { let v: u32 = 0x469f10u32; cpu.w32(0xcdba48u32, v); }
  { let v: u32 = 0x469f40u32; cpu.w32(0xcdb878u32, v); }
  { let v: u32 = 0x469f70u32; cpu.w32(0xcdba18u32, v); }
  { let v: u32 = 0x46a030u32; cpu.w32(0xcdba5cu32, v); }
  { let v: u32 = 0x46a070u32; cpu.w32(0xcdb7ccu32, v); }
  { let v: u32 = 0x46a0b0u32; cpu.w32(0xcdb7d4u32, v); }
  { let v: u32 = 0x46a100u32; cpu.w32(0xcdbac4u32, v); }
  { let v: u32 = 0x46a140u32; cpu.w32(0xcdbac0u32, v); }
  { let v: u32 = 0x46a190u32; cpu.w32(0xcdbb8cu32, v); }
  { let v: u32 = 0x46a1d0u32; cpu.w32(0xcdbc58u32, v); }
  { let v: u32 = 0x46a200u32; cpu.w32(0xcdbaf0u32, v); }
  { let v: u32 = 0x46a230u32; cpu.w32(0xcdb7e4u32, v); }
  { let v: u32 = 0x46a2d0u32; cpu.w32(0xcdbcbcu32, v); }
  { let v: u32 = 0x46a310u32; cpu.w32(0xcdb844u32, v); }
  { let v: u32 = 0x46a360u32; cpu.w32(0xcdbc18u32, v); }
  { let v: u32 = 0x46a4f0u32; cpu.w32(0xcdbaf4u32, v); }
  { let v: u32 = 0x46a680u32; cpu.w32(0xcdbb88u32, v); }
  { let v: u32 = 0x46a6b0u32; cpu.w32(0xcdbb38u32, v); }
  { let v: u32 = 0x46a6e0u32; cpu.w32(0xcdb7c0u32, v); }
  { let v: u32 = 0x46a7a0u32; cpu.w32(0xcdb764u32, v); }
  { let v: u32 = 0x46a7e0u32; cpu.w32(0xcdba6cu32, v); }
  { let v: u32 = 0x46a810u32; cpu.w32(0xcdb99cu32, v); }
  { let v: u32 = 0x46a840u32; cpu.w32(0xcdb94cu32, v); }
  { let v: u32 = 0x46a870u32; cpu.w32(0xcdb7c4u32, v); }
  { let v: u32 = 0x46aa00u32; cpu.w32(0xcdbbc4u32, v); }
  { let v: u32 = 0x46ab90u32; cpu.w32(0xcdb820u32, v); }
  { let v: u32 = 0x46abb0u32; cpu.w32(0xcdb794u32, v); }
  { let v: u32 = 0x46abd0u32; cpu.w32(0xcdbb60u32, v); }
  { let v: u32 = 0x46ac00u32; cpu.w32(0xcdb95cu32, v); }
  { let v: u32 = 0x46ac30u32; cpu.w32(0xcdbb54u32, v); }
  { let v: u32 = 0x46ac60u32; cpu.w32(0xcdb928u32, v); }
  { let v: u32 = 0x46ac90u32; cpu.w32(0xcdbb50u32, v); }
  { let v: u32 = 0x46acc0u32; cpu.w32(0xcdb908u32, v); }
  { let v: u32 = 0x46acf0u32; cpu.w32(0xcdbb40u32, v); }
  { let v: u32 = 0x46ad20u32; cpu.w32(0xcdb944u32, v); }
  { let v: u32 = 0x46ad50u32; cpu.w32(0xcdbc04u32, v); }
  { let v: u32 = 0x46ad80u32; cpu.w32(0xcdbc00u32, v); }
  { let v: u32 = 0x46adc0u32; cpu.w32(0xcdb814u32, v); }
  { let v: u32 = 0x46adf0u32; cpu.w32(0xcdb818u32, v); }
  { let v: u32 = 0x46ae20u32; cpu.w32(0xcdb84cu32, v); }
  { let v: u32 = 0x46ae50u32; cpu.w32(0xcdbc1cu32, v); }
  { let v: u32 = 0x46ae70u32; cpu.w32(0xcdbad4u32, v); }
  { let v: u32 = 0x46ae90u32; cpu.w32(0xcdbb5cu32, v); }
  { let v: u32 = 0x46aec0u32; cpu.w32(0xcdba9cu32, v); }
  { let v: u32 = 0x46aef0u32; cpu.w32(0xcdbb44u32, v); }
  { let v: u32 = 0x46af20u32; cpu.w32(0xcdbaa4u32, v); }
  { let v: u32 = 0x46af50u32; cpu.w32(0xcdbb70u32, v); }
  { let v: u32 = 0x46af80u32; cpu.w32(0xcdb748u32, v); }
  { let v: u32 = 0x46afe0u32; cpu.w32(0xcdb714u32, v); }
  { let v: u32 = 0x46b010u32; cpu.w32(0xcdba20u32, v); }
  { let v: u32 = 0x46b040u32; cpu.w32(0xcdba68u32, v); }
  { let v: u32 = 0x46b070u32; cpu.w32(0xcdbbfcu32, v); }
  { let v: u32 = 0x46b0a0u32; cpu.w32(0xcdba14u32, v); }
  { let v: u32 = 0x46b0d0u32; cpu.w32(0xcdb8f8u32, v); }
  { let v: u32 = 0x46b0f0u32; cpu.w32(0xcdb834u32, v); }
  { let v: u32 = 0x46b120u32; cpu.w32(0xcdb874u32, v); }
  { let v: u32 = 0x46b150u32; cpu.w32(0xcdb990u32, v); }
  { let v: u32 = 0x46b180u32; cpu.w32(0xcdba04u32, v); }
  { let v: u32 = 0x46b1b0u32; cpu.w32(0xcdb74cu32, v); }
  { let v: u32 = 0x46b1e0u32; cpu.w32(0xcdb77cu32, v); }
  { let v: u32 = 0x46b210u32; cpu.w32(0xcdb760u32, v); }
  { let v: u32 = 0x46b240u32; cpu.w32(0xcdb924u32, v); }
  { let v: u32 = 0x46b270u32; cpu.w32(0xcdb90cu32, v); }
  { let v: u32 = 0x46b2a0u32; cpu.w32(0xcdbaccu32, v); }
  { let v: u32 = 0x46b2d0u32; cpu.w32(0xcdbc4cu32, v); }
  { let v: u32 = 0x46b300u32; cpu.w32(0xcdbb2cu32, v); }
  { let v: u32 = 0x46b330u32; cpu.w32(0xcdba58u32, v); }
  { let v: u32 = 0x46b360u32; cpu.w32(0xcdb734u32, v); }
  { let v: u32 = 0x46b390u32; cpu.w32(0xcdba94u32, v); }
  { let v: u32 = 0x46b3c0u32; cpu.w32(0xcdba64u32, v); }
  { let v: u32 = 0x46b3f0u32; cpu.w32(0xcdba4cu32, v); }
  { let v: u32 = 0x46b420u32; cpu.w32(0xcdb894u32, v); }
  { let v: u32 = 0x46b450u32; cpu.w32(0xcdb88cu32, v); }
  { let v: u32 = 0x46b480u32; cpu.w32(0xcdb880u32, v); }
  { let v: u32 = 0x46b4b0u32; cpu.w32(0xcdb848u32, v); }
  { let v: u32 = 0x46b4f0u32; cpu.w32(0xcdbb78u32, v); }
  { let v: u32 = 0x46b520u32; cpu.w32(0xcdbb7cu32, v); }
  { let v: u32 = 0x46b550u32; cpu.w32(0xcdb980u32, v); }
  { let v: u32 = 0x46b580u32; cpu.w32(0xcdb970u32, v); }
  { let v: u32 = 0x46b5b0u32; cpu.w32(0xcdbc14u32, v); }
  { let v: u32 = 0x46b5e0u32; cpu.w32(0xcdb830u32, v); }
  { let v: u32 = 0x46b610u32; cpu.w32(0xcdb8fcu32, v); }
  { let v: u32 = 0x46b640u32; cpu.w32(0xcdbaa8u32, v); }
  { let v: u32 = 0x46b670u32; cpu.w32(0xcdb8e0u32, v); }
  { let v: u32 = 0x46b6a0u32; cpu.w32(0xcdbab0u32, v); }
  { let v: u32 = 0x46b6d0u32; cpu.w32(0xcdb948u32, v); }
  { let v: u32 = 0x46b700u32; cpu.w32(0xcdbaacu32, v); }
  { let v: u32 = 0x46b730u32; cpu.w32(0xcdb950u32, v); }
  { let v: u32 = 0x46b760u32; cpu.w32(0xcdbab8u32, v); }
  { let v: u32 = 0x46b790u32; cpu.w32(0xcdb938u32, v); }
  { let v: u32 = 0x46b7c0u32; cpu.w32(0xcdb914u32, v); }
  { let v: u32 = 0x46b7f0u32; cpu.w32(0xcdb9c0u32, v); }
  { let v: u32 = 0x46b820u32; cpu.w32(0xcdbb80u32, v); }
  { let v: u32 = 0x46b840u32; cpu.w32(0xcdbb74u32, v); }
  { let v: u32 = 0x46b870u32; cpu.w32(0xcdbbbcu32, v); }
  { let v: u32 = 0x46b8a0u32; cpu.w32(0xcdb87cu32, v); }
  { let v: u32 = 0x46b8d0u32; cpu.w32(0xcdbb6cu32, v); }
  { let v: u32 = 0x46b900u32; cpu.w32(0xcdb708u32, v); }
  { let v: u32 = 0x46b930u32; cpu.w32(0xcdbaa0u32, v); }
  { let v: u32 = 0x46b960u32; cpu.w32(0xcdb70cu32, v); }
  { let v: u32 = 0x46b990u32; cpu.w32(0xcdba74u32, v); }
  { let v: u32 = 0x46b9c0u32; cpu.w32(0xcdba28u32, v); }
  { let v: u32 = 0x46b9f0u32; cpu.w32(0xcdbb90u32, v); }
  { let v: u32 = 0x46ba20u32; cpu.w32(0xcdba24u32, v); }
  { let v: u32 = 0x46ba50u32; cpu.w32(0xcdbb9cu32, v); }
  { let v: u32 = 0x46ba80u32; cpu.w32(0xcdbc64u32, v); }
  { let v: u32 = 0x46bab0u32; cpu.w32(0xcdb8a4u32, v); }
  { let v: u32 = 0x46bae0u32; cpu.w32(0xcdb704u32, v); }
  { let v: u32 = 0x46bb10u32; cpu.w32(0xcdb780u32, v); }
  { let v: u32 = 0x46bb30u32; cpu.w32(0xcdb858u32, v); }
  { let v: u32 = 0x46bb60u32; cpu.w32(0xcdb854u32, v); }
  { let v: u32 = 0x46bb90u32; cpu.w32(0xcdb8dcu32, v); }
  { let v: u32 = 0x46bbc0u32; cpu.w32(0xcdbb68u32, v); }
  { let v: u32 = 0x46bbf0u32; cpu.w32(0xcdb96cu32, v); }
  { let v: u32 = 0x46bc40u32; cpu.w32(0xcdb910u32, v); }
  { let v: u32 = 0x46bc80u32; cpu.w32(0xcdb920u32, v); }
  { let v: u32 = 0x46bcf0u32; cpu.w32(0xcdb92cu32, v); }
  { let v: u32 = 0x46bd40u32; cpu.w32(0xcdba44u32, v); }
  { let v: u32 = 0x46bd80u32; cpu.w32(0xcdba3cu32, v); }
  { let v: u32 = 0x46bdb0u32; cpu.w32(0xcdba38u32, v); }
  { let v: u32 = 0x46be00u32; cpu.w32(0xcdba34u32, v); }
  { let v: u32 = 0x46be40u32; cpu.w32(0xcdbbf0u32, v); }
  { let v: u32 = 0x46be70u32; cpu.w32(0xcdb8acu32, v); }
  { let v: u32 = 0x46bea0u32; cpu.w32(0xcdbbe8u32, v); }
  { let v: u32 = 0x46bed0u32; cpu.w32(0xcdb898u32, v); }
  { let v: u32 = 0x46bf00u32; cpu.w32(0xcdb8b4u32, v); }
  { let v: u32 = 0x46bf30u32; cpu.w32(0xcdba40u32, v); }
  { let v: u32 = 0x46bf60u32; cpu.w32(0xcdba10u32, v); }
  { let v: u32 = 0x46bf90u32; cpu.w32(0xcdb89cu32, v); }
  { let v: u32 = 0x46bfc0u32; cpu.w32(0xcdbbb4u32, v); }
  { let v: u32 = 0x46bff0u32; cpu.w32(0xcdb838u32, v); }
  { let v: u32 = 0x46c020u32; cpu.w32(0xcdbbacu32, v); }
  { let v: u32 = 0x46c060u32; cpu.w32(0xcdb824u32, v); }
  { let v: u32 = 0x46c090u32; cpu.w32(0xcdbbc0u32, v); }
  { let v: u32 = 0x46c0c0u32; cpu.w32(0xcdb82cu32, v); }
  { let v: u32 = 0x46c0f0u32; cpu.w32(0xcdbc8cu32, v); }
  { let v: u32 = 0x46c120u32; cpu.w32(0xcdb81cu32, v); }
  { let v: u32 = 0x46c150u32; cpu.w32(0xcdbca8u32, v); }
  { let v: u32 = 0x46c180u32; cpu.w32(0xcdb7b4u32, v); }
  { let v: u32 = 0x46c1b0u32; cpu.w32(0xcdb9b4u32, v); }
  { let v: u32 = 0x46c1e0u32; cpu.w32(0xcdb918u32, v); }
  { let v: u32 = 0x46c240u32; cpu.w32(0xcdbc40u32, v); }
  { let v: u32 = 0x46c270u32; cpu.w32(0xcdb724u32, v); }
  { let v: u32 = 0x46c2a0u32; cpu.w32(0xcdb7a4u32, v); }
  { let v: u32 = 0x46c2d0u32; cpu.w32(0xcdb738u32, v); }
  { let v: u32 = 0x46c300u32; cpu.w32(0xcdbc2cu32, v); }
  { let v: u32 = 0x46c330u32; cpu.w32(0xcdbc24u32, v); }
  { let v: u32 = 0x46c360u32; cpu.w32(0xcdbc30u32, v); }
  { let v: u32 = 0x46c390u32; cpu.w32(0xcdbc38u32, v); }
  { let v: u32 = 0x46c3c0u32; cpu.w32(0xcdbae4u32, v); }
  { let v: u32 = 0x46c3f0u32; cpu.w32(0xcdba80u32, v); }
  { let v: u32 = 0x46c420u32; cpu.w32(0xcdb91cu32, v); }
  { let v: u32 = 0x46c450u32; cpu.w32(0xcdb8c4u32, v); }
  { let v: u32 = 0x46c480u32; cpu.w32(0xcdbc0cu32, v); }
  { let v: u32 = 0x46c4b0u32; cpu.w32(0xcdbae0u32, v); }
  { let v: u32 = 0x46c4d0u32; cpu.w32(0xcdb83cu32, v); }
  { let v: u32 = 0x46c4f0u32; cpu.w32(0xcdbadcu32, v); }
  { let v: u32 = 0x46c510u32; cpu.w32(0xcdb7d8u32, v); }
  { let v: u32 = 0x46c530u32; cpu.w32(0xcdbc60u32, v); }
  { let v: u32 = 0x46c560u32; cpu.w32(0xcdba54u32, v); }
  { let v: u32 = 0x46c590u32; cpu.w32(0xcdb778u32, v); }
  { let v: u32 = 0x46c5c0u32; cpu.w32(0xcdb8b0u32, v); }
  { let v: u32 = 0x46c5e0u32; cpu.w32(0xcdb93cu32, v); }
  { let v: u32 = 0x46c610u32; cpu.w32(0xcdb958u32, v); }
  { let v: u32 = 0x46c640u32; cpu.w32(0xcdb78cu32, v); }
  { let v: u32 = 0x46c670u32; cpu.w32(0xcdb954u32, v); }
  { let v: u32 = 0x46c6a0u32; cpu.w32(0xcdb798u32, v); }
  { let v: u32 = 0x46c6d0u32; cpu.w32(0xcdb964u32, v); }
  { let v: u32 = 0x46c700u32; cpu.w32(0xcdb7a0u32, v); }
  { let v: u32 = 0x46c730u32; cpu.w32(0xcdb8c0u32, v); }
  { let v: u32 = 0x46c760u32; cpu.w32(0xcdb728u32, v); }
  { let v: u32 = 0x46c790u32; cpu.w32(0xcdb968u32, v); }
  { let v: u32 = 0x46c7d0u32; cpu.w32(0xcdb79cu32, v); }
  { let v: u32 = 0x46c800u32; cpu.w32(0xcdb960u32, v); }
  { let v: u32 = 0x46c830u32; cpu.w32(0xcdb7a8u32, v); }
  { let v: u32 = 0x46c860u32; cpu.w32(0xcdb978u32, v); }
  { let v: u32 = 0x46c890u32; cpu.w32(0xcdb754u32, v); }
  { let v: u32 = 0x46c8c0u32; cpu.w32(0xcdb8c8u32, v); }
  { let v: u32 = 0x46c8f0u32; cpu.w32(0xcdb740u32, v); }
  { let v: u32 = 0x46c920u32; cpu.w32(0xcdb97cu32, v); }
  { let v: u32 = 0x46c970u32; cpu.w32(0xcdb750u32, v); }
  { let v: u32 = 0x46c9a0u32; cpu.w32(0xcdb974u32, v); }
  { let v: u32 = 0x46c9d0u32; cpu.w32(0xcdb75cu32, v); }
  { let v: u32 = 0x46ca00u32; cpu.w32(0xcdb984u32, v); }
  { let v: u32 = 0x46ca30u32; cpu.w32(0xcdb774u32, v); }
  { let v: u32 = 0x46ca60u32; cpu.w32(0xcdb8d4u32, v); }
  { let v: u32 = 0x46ca90u32; cpu.w32(0xcdb700u32, v); }
  { let v: u32 = 0x46cac0u32; cpu.w32(0xcdb7acu32, v); }
  { let v: u32 = 0x46caf0u32; cpu.w32(0xcdb758u32, v); }
  { let v: u32 = 0x46cb30u32; cpu.w32(0xcdb7b0u32, v); }
  { let v: u32 = 0x46cb80u32; cpu.w32(0xcdb710u32, v); }
  { let v: u32 = 0x46cbb0u32; cpu.w32(0xcdb7b8u32, v); }
  { let v: u32 = 0x46cbe0u32; cpu.w32(0xcdb718u32, v); }
  { let v: u32 = 0x46cc10u32; cpu.w32(0xcdb7dcu32, v); }
  { let v: u32 = 0x46cc40u32; cpu.w32(0xcdb790u32, v); }
  { let v: u32 = 0x46cc70u32; cpu.w32(0xcdb7d0u32, v); }
  { let v: u32 = 0x46cca0u32; cpu.w32(0xcdb76cu32, v); }
  { let v: u32 = 0x46ccd0u32; cpu.w32(0xcdba50u32, v); }
  { let v: u32 = 0x46cd00u32; cpu.w32(0xcdb730u32, v); }
  { let v: u32 = 0x46cd50u32; cpu.w32(0xcdb72cu32, v); }
  { let v: u32 = 0x46cd80u32; cpu.w32(0xcdb868u32, v); }
  { let v: u32 = 0x46cdc0u32; cpu.w32(0xcdb870u32, v); }
  { let v: u32 = 0x46cdf0u32; cpu.w32(0xcdbb98u32, v); }
  { let v: u32 = 0x46ce30u32; cpu.w32(0xcdb828u32, v); }
  { let v: u32 = 0x46ce60u32; cpu.w32(0xcdbbb0u32, v); }
  { let v: u32 = 0x46ce90u32; cpu.w32(0xcdb8d0u32, v); }
  { let v: u32 = 0x46cec0u32; cpu.w32(0xcdb8a0u32, v); }
  { let v: u32 = 0x46cef0u32; cpu.w32(0xcdb8f4u32, v); }
  { let v: u32 = 0x46cf20u32; cpu.w32(0xcdbcacu32, v); }
  { let v: u32 = 0x46cf50u32; cpu.w32(0xcdba1cu32, v); }
  { let v: u32 = 0x46cf80u32; cpu.w32(0xcdbcb8u32, v); }
  { let v: u32 = 0x46cfb0u32; cpu.w32(0xcdb9ecu32, v); }
  { let v: u32 = 0x46cfe0u32; cpu.w32(0xcdbc88u32, v); }
  { let v: u32 = 0x46d010u32; cpu.w32(0xcdba08u32, v); }
  { let v: u32 = 0x46d040u32; cpu.w32(0xcdbc6cu32, v); }
  { let v: u32 = 0x46d070u32; cpu.w32(0xcdb994u32, v); }
  { let v: u32 = 0x46d0a0u32; cpu.w32(0xcdbcb0u32, v); }
  { let v: u32 = 0x46d0d0u32; cpu.w32(0xcdba00u32, v); }
  { let v: u32 = 0x46d100u32; cpu.w32(0xcdbc90u32, v); }
  { let v: u32 = 0x46d130u32; cpu.w32(0xcdb9c4u32, v); }
  { let v: u32 = 0x46d160u32; cpu.w32(0xcdbca0u32, v); }
  { let v: u32 = 0x46d190u32; cpu.w32(0xcdb9d4u32, v); }
  { let v: u32 = 0x46d1c0u32; cpu.w32(0xcdbc7cu32, v); }
  { let v: u32 = 0x46d1f0u32; cpu.w32(0xcdbb08u32, v); }
  { let v: u32 = 0x46d220u32; cpu.w32(0xcdbc84u32, v); }
  { let v: u32 = 0x46d260u32; cpu.w32(0xcdb9ccu32, v); }
  { let v: u32 = 0x46d290u32; cpu.w32(0xcdbca4u32, v); }
  { let v: u32 = 0x46d2c0u32; cpu.w32(0xcdb9a8u32, v); }
  { let v: u32 = 0x46d2f0u32; cpu.w32(0xcdbc74u32, v); }
  { let v: u32 = 0x46d320u32; cpu.w32(0xcdb9bcu32, v); }
  { let v: u32 = 0x46d350u32; cpu.w32(0xcdbc50u32, v); }
  { let v: u32 = 0x46d380u32; cpu.w32(0xcdbad8u32, v); }
  { let v: u32 = 0x46d3b0u32; cpu.w32(0xcdbc94u32, v); }
  { let v: u32 = 0x46d400u32; cpu.w32(0xcdb9acu32, v); }
  { let v: u32 = 0x46d430u32; cpu.w32(0xcdbc78u32, v); }
  { let v: u32 = 0x46d460u32; cpu.w32(0xcdb98cu32, v); }
  { let v: u32 = 0x46d490u32; cpu.w32(0xcdbc80u32, v); }
  { let v: u32 = 0x46d4c0u32; cpu.w32(0xcdb9a4u32, v); }
  { let v: u32 = 0x46d4f0u32; cpu.w32(0xcdbc5cu32, v); }
  { let v: u32 = 0x46d520u32; cpu.w32(0xcdbabcu32, v); }
  { let v: u32 = 0x46d550u32; cpu.w32(0xcdb930u32, v); }
  { let v: u32 = 0x46d610u32; cpu.w32(0xcdb768u32, v); }
  { let v: u32 = 0x46d650u32; cpu.w32(0xcdbbecu32, v); }
  { let v: u32 = 0x46d680u32; cpu.w32(0xcdb770u32, v); }
  { let v: u32 = 0x46d6c0u32; cpu.w32(0xcdbba8u32, v); }
  { let v: u32 = 0x46d6f0u32; cpu.w32(0xcdb71cu32, v); }
  { let v: u32 = 0x46d720u32; cpu.w32(0xcdbae8u32, v); }
  { let v: u32 = 0x46d750u32; cpu.w32(0xcdb788u32, v); }
  { let v: u32 = 0x46d780u32; cpu.w32(0xcdbab4u32, v); }
  { let v: u32 = 0x46d7b0u32; cpu.w32(0xcdb784u32, v); }
  { let v: u32 = 0x46d7e0u32; cpu.w32(0xcdbac8u32, v); }
  { let v: u32 = 0x46d810u32; cpu.w32(0xcdb900u32, v); }
  { let v: u32 = 0x46d860u32; cpu.w32(0xcdb904u32, v); }
  { let v: u32 = 0x46d8b0u32; cpu.w32(0xcdb9f8u32, v); }
  { let v: u32 = 0x46d8f0u32; cpu.w32(0xcdb7c8u32, v); }
  { let v: u32 = 0x46d920u32; cpu.w32(0xcdb9fcu32, v); }
  { let v: u32 = 0x46d960u32; cpu.w32(0xcdb7e0u32, v); }
  { let v: u32 = 0x46d990u32; cpu.w32(0xcdba90u32, v); }
  { let v: u32 = 0x46d9d0u32; cpu.w32(0xcdba98u32, v); }
  { let v: u32 = 0x46da20u32; cpu.w32(0xcdb9e0u32, v); }
  { let v: u32 = 0x46da60u32; cpu.w32(0xcdb9e8u32, v); }
  { let v: u32 = 0x46da90u32; cpu.w32(0xcdbc08u32, v); }
  { let v: u32 = 0x46dac0u32; cpu.w32(0xcdba0cu32, v); }
  { let v: u32 = 0x46daf0u32; cpu.w32(0xcdbc10u32, v); }
  { let v: u32 = 0x46db20u32; cpu.w32(0xcdb9f4u32, v); }
  { let v: u32 = 0x46db50u32; cpu.w32(0xcdbbd8u32, v); }
  { let v: u32 = 0x46db80u32; cpu.w32(0xcdb9d0u32, v); }
  { let v: u32 = 0x46dbb0u32; cpu.w32(0xcdbbe4u32, v); }
  { let v: u32 = 0x46dbe0u32; cpu.w32(0xcdb988u32, v); }
  { let v: u32 = 0x46dc10u32; cpu.w32(0xcdbbd4u32, v); }
  { let v: u32 = 0x46dc50u32; cpu.w32(0xcdb9f0u32, v); }
  { let v: u32 = 0x46dc80u32; cpu.w32(0xcdbbe0u32, v); }
  { let v: u32 = 0x46dcb0u32; cpu.w32(0xcdb9dcu32, v); }
  { let v: u32 = 0x46dce0u32; cpu.w32(0xcdbbccu32, v); }
  { let v: u32 = 0x46dd10u32; cpu.w32(0xcdb9b0u32, v); }
  { let v: u32 = 0x46dd40u32; cpu.w32(0xcdbba4u32, v); }
  { let v: u32 = 0x46dd70u32; cpu.w32(0xcdbafcu32, v); }
  { let v: u32 = 0x46dda0u32; cpu.w32(0xcdbbc8u32, v); }
  { let v: u32 = 0x46ddf0u32; cpu.w32(0xcdb9c8u32, v); }
  { let v: u32 = 0x46de20u32; cpu.w32(0xcdbbd0u32, v); }
  { let v: u32 = 0x46de50u32; cpu.w32(0xcdb9b8u32, v); }
  { let v: u32 = 0x46de80u32; cpu.w32(0xcdbbf8u32, v); }
  { let v: u32 = 0x46deb0u32; cpu.w32(0xcdb998u32, v); }
  { let v: u32 = 0x46dee0u32; cpu.w32(0xcdbba0u32, v); }
  { let v: u32 = 0x46df10u32; cpu.w32(0xcdbad0u32, v); }
  { let v: u32 = 0x46df40u32; cpu.w32(0xcdb7f4u32, v); }
  { let v: u32 = 0x46e000u32; cpu.w32(0xcdba8cu32, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x468086 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4672d2; continue; }
  pc = 0x46808e; continue;
 }
 0x46808e => {
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x468095 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4680bc; continue; }
  pc = 0x468099; continue;
 }
 0x468099 => {
  { let v = 0x4f5670u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4680a4); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4680af); f_004c2b3c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcdad68u32, v); }
  pc = 0x4680bc; continue;
 }
 0x4680bc => {
  { let v: u32 = cpu.r32(0x72e284u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x72d880u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcdbaf8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb9e4u32, v); }
  { let v: u32 = cpu.r32(0x72e338u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb890u32, v); }
  { let v: u32 = cpu.r32(0x72d778u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb86cu32, v); }
  { let v: u32 = cpu.r32(0x72d878u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb8f0u32, v); }
  { let v: u32 = cpu.r32(0x72e274u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc54u32, v); }
  { let v: u32 = cpu.r32(0x72d88cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9a0u32, v); }
  { let v: u32 = cpu.r32(0x72e1d8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb0cu32, v); }
  { let v: u32 = cpu.r32(0x72d898u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba70u32, v); }
  { let v: u32 = cpu.r32(0x72e300u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb48u32, v); }
  { let v: u32 = cpu.r32(0x72d6a4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb9d8u32, v); }
  { let v: u32 = cpu.r32(0x72d8b8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba60u32, v); }
  { let v: u32 = cpu.r32(0x72d73cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb888u32, v); }
  { let v: u32 = cpu.r32(0x72e280u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb94u32, v); }
  { let v: u32 = cpu.r32(0x72e2d0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb8ccu32, v); }
  { let v: u32 = cpu.r32(0x72d67cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb73cu32, v); }
  { let v: u32 = cpu.r32(0x72e198u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb8ecu32, v); }
  { let v: u32 = cpu.r32(0x72e37cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb3cu32, v); }
  { let v: u32 = cpu.r32(0x72e1b4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb58u32, v); }
  { let v: u32 = cpu.r32(0x72e358u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc68u32, v); }
  { let v: u32 = cpu.r32(0x72e1b0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb64u32, v); }
  { let v: u32 = cpu.r32(0x72e364u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbcb4u32, v); }
  { let v: u32 = cpu.r32(0x72e1e4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb7ecu32, v); }
  { let v: u32 = cpu.r32(0x72e2c8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc9cu32, v); }
  { let v: u32 = cpu.r32(0x72e1dcu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb804u32, v); }
  { let v: u32 = cpu.r32(0x72e308u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc34u32, v); }
  { let v: u32 = cpu.r32(0x72e2fcu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb80cu32, v); }
  { let v: u32 = cpu.r32(0x72d770u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb14u32, v); }
  { let v: u32 = cpu.r32(0x72e304u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb20u32, v); }
  { let v: u32 = cpu.r32(0x72d738u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb744u32, v); }
  { let v: u32 = cpu.r32(0x72e2f4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb1cu32, v); }
  { let v: u32 = cpu.r32(0x72d724u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb720u32, v); }
  { let v: u32 = cpu.r32(0x72e1acu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb30u32, v); }
  { let v: u32 = cpu.r32(0x72e360u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb85cu32, v); }
  { let v: u32 = cpu.r32(0x72e1f0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb7e8u32, v); }
  { let v: u32 = cpu.r32(0x72e2c4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc98u32, v); }
  { let v: u32 = cpu.r32(0x72e1ecu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7f8u32, v); }
  { let v: u32 = cpu.r32(0x72e2dcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc3cu32, v); }
  { let v: u32 = cpu.r32(0x72e1f4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb800u32, v); }
  { let v: u32 = cpu.r32(0x72e2acu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc28u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb808u32, v); }
  { let v: u32 = cpu.r32(0x72e180u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x72e270u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc44u32, v); }
  { let v: u32 = cpu.r32(0x72e2f0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb810u32, v); }
  { let v: u32 = cpu.r32(0x72d720u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb24u32, v); }
  { let v: u32 = cpu.r32(0x72e2f8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb34u32, v); }
  { let v: u32 = cpu.r32(0x72d70cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb850u32, v); }
  { let v: u32 = cpu.r32(0x72e278u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb28u32, v); }
  { let v: u32 = cpu.r32(0x72d6e8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb840u32, v); }
  { let v: u32 = cpu.r32(0x72e220u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb10u32, v); }
  { let v: u32 = cpu.r32(0x72d77cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb7bcu32, v); }
  { let v: u32 = cpu.r32(0x72d79cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba48u32, v); }
  { let v: u32 = cpu.r32(0x72d7f0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb878u32, v); }
  { let v: u32 = cpu.r32(0x72e29cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdba18u32, v); }
  { let v: u32 = cpu.r32(0x72e290u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba5cu32, v); }
  { let v: u32 = cpu.r32(0x72e238u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7ccu32, v); }
  { let v: u32 = cpu.r32(0x72e214u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb7d4u32, v); }
  { let v: u32 = cpu.r32(0x72e28cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbac4u32, v); }
  { let v: u32 = cpu.r32(0x72d860u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbac0u32, v); }
  { let v: u32 = cpu.r32(0x72e288u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb8cu32, v); }
  { let v: u32 = cpu.r32(0x72d6a0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc58u32, v); }
  { let v: u32 = cpu.r32(0x72e2e0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaf0u32, v); }
  { let v: u32 = cpu.r32(0x72dd2cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb7e4u32, v); }
  { let v: u32 = cpu.r32(0x72d764u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbcbcu32, v); }
  { let v: u32 = cpu.r32(0x72e2ecu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb844u32, v); }
  { let v: u32 = cpu.r32(0x72d7a0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc18u32, v); }
  { let v: u32 = cpu.r32(0x72d7ccu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbaf4u32, v); }
  { let v: u32 = cpu.r32(0x72e318u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb88u32, v); }
  { let v: u32 = cpu.r32(0x72dd00u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb38u32, v); }
  { let v: u32 = cpu.r32(0x72d69cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb7c0u32, v); }
  { let v: u32 = cpu.r32(0x72e35cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb764u32, v); }
  { let v: u32 = cpu.r32(0x72d72cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdba6cu32, v); }
  { let v: u32 = cpu.r32(0x72d768u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb99cu32, v); }
  { let v: u32 = cpu.r32(0x72d844u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb94cu32, v); }
  { let v: u32 = cpu.r32(0x72d850u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb7c4u32, v); }
  { let v: u32 = cpu.r32(0x72e234u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbbc4u32, v); }
  { let v: u32 = cpu.r32(0x72d6b4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb820u32, v); }
  { let v: u32 = cpu.r32(0x72d74cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb794u32, v); }
  { let v: u32 = cpu.r32(0x72d874u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb60u32, v); }
  { let v: u32 = cpu.r32(0x72d734u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb95cu32, v); }
  { let v: u32 = cpu.r32(0x72d870u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb54u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb928u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb50u32, v); }
  { let v: u32 = cpu.r32(0x72d760u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x72d868u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x72d754u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb908u32, v); }
  { let v: u32 = cpu.r32(0x72e2ccu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb40u32, v); }
  { let v: u32 = cpu.r32(0x72e2d8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb944u32, v); }
  { let v: u32 = cpu.r32(0x72d8a8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc04u32, v); }
  { let v: u32 = cpu.r32(0x72d8a0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc00u32, v); }
  { let v: u32 = cpu.r32(0x72d7acu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb814u32, v); }
  { let v: u32 = cpu.r32(0x72e34cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb818u32, v); }
  { let v: u32 = cpu.r32(0x72d68cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb84cu32, v); }
  { let v: u32 = cpu.r32(0x72e36cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc1cu32, v); }
  { let v: u32 = cpu.r32(0x72e2d4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbad4u32, v); }
  { let v: u32 = cpu.r32(0x72e370u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb5cu32, v); }
  { let v: u32 = cpu.r32(0x72e374u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba9cu32, v); }
  { let v: u32 = cpu.r32(0x72d748u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb44u32, v); }
  { let v: u32 = cpu.r32(0x72dcccu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbaa4u32, v); }
  { let v: u32 = cpu.r32(0xcdb884u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb70u32, v); }
  { let v: u32 = cpu.r32(0x72dd34u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb748u32, v); }
  { let v: u32 = cpu.r32(0x72d790u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb714u32, v); }
  { let v: u32 = cpu.r32(0x72dd3cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba20u32, v); }
  { let v: u32 = cpu.r32(0x72e204u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdba68u32, v); }
  { let v: u32 = cpu.r32(0xcdbbdcu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbbfcu32, v); }
  { let v: u32 = cpu.r32(0x72dcf8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba14u32, v); }
  { let v: u32 = cpu.r32(0x72e320u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb8f8u32, v); }
  { let v: u32 = cpu.r32(0x72e21cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb834u32, v); }
  { let v: u32 = cpu.r32(0x72e224u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb874u32, v); }
  { let v: u32 = cpu.r32(0x72d668u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb990u32, v); }
  { let v: u32 = cpu.r32(0x72d6a8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba04u32, v); }
  { let v: u32 = cpu.r32(0x72d6c0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb74cu32, v); }
  { let v: u32 = cpu.r32(0x72e2b4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb77cu32, v); }
  { let v: u32 = cpu.r32(0x72e2e4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb760u32, v); }
  { let v: u32 = cpu.r32(0x72e378u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb924u32, v); }
  { let v: u32 = cpu.r32(0x72e1d0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb90cu32, v); }
  { let v: u32 = cpu.r32(0x72e190u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbaccu32, v); }
  { let v: u32 = cpu.r32(0x72e2c0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc4cu32, v); }
  { let v: u32 = cpu.r32(0x72e2b0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb2cu32, v); }
  { let v: u32 = cpu.r32(0xcdbc70u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba58u32, v); }
  { let v: u32 = cpu.r32(0x72d784u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb734u32, v); }
  { let v: u32 = cpu.r32(0x72d788u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdba94u32, v); }
  { let v: u32 = cpu.r32(0x72e24cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba64u32, v); }
  { let v: u32 = cpu.r32(0x72e228u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba4cu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb894u32, v); }
  { let v: u32 = cpu.r32(0x72e22cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x72dd30u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb88cu32, v); }
  { let v: u32 = cpu.r32(0x72d81cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb880u32, v); }
  { let v: u32 = cpu.r32(0x72d820u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb848u32, v); }
  { let v: u32 = cpu.r32(0x72d670u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb78u32, v); }
  { let v: u32 = cpu.r32(0x72d680u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb7cu32, v); }
  { let v: u32 = cpu.r32(0x72d6b0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb980u32, v); }
  { let v: u32 = cpu.r32(0x72e244u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb970u32, v); }
  { let v: u32 = cpu.r32(0x72d7a8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc14u32, v); }
  { let v: u32 = cpu.r32(0x72e20cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb830u32, v); }
  { let v: u32 = cpu.r32(0x72e2bcu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb8fcu32, v); }
  { let v: u32 = cpu.r32(0x72e210u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbaa8u32, v); }
  { let v: u32 = cpu.r32(0x72d704u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb8e0u32, v); }
  { let v: u32 = cpu.r32(0x72e1fcu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbab0u32, v); }
  { let v: u32 = cpu.r32(0x72d6f4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb948u32, v); }
  { let v: u32 = cpu.r32(0x72e248u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbaacu32, v); }
  { let v: u32 = cpu.r32(0x72d6d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb950u32, v); }
  { let v: u32 = cpu.r32(0x72d6d4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbab8u32, v); }
  { let v: u32 = cpu.r32(0x72e27cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb938u32, v); }
  { let v: u32 = cpu.r32(0x72e1c0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb914u32, v); }
  { let v: u32 = cpu.r32(0x72dd38u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9c0u32, v); }
  { let v: u32 = cpu.r32(0xcdb864u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb80u32, v); }
  { let v: u32 = cpu.r32(0xcdba2cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb74u32, v); }
  { let v: u32 = cpu.r32(0xcdba88u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbbcu32, v); }
  { let v: u32 = cpu.r32(0x72e340u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb87cu32, v); }
  { let v: u32 = cpu.r32(0x72e2e8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb6cu32, v); }
  { let v: u32 = cpu.r32(0x72e348u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb708u32, v); }
  { let v: u32 = cpu.r32(0x72e2a8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbaa0u32, v); }
  { let v: u32 = cpu.r32(0x72e268u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb70cu32, v); }
  { let v: u32 = cpu.r32(0x72d8bcu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba74u32, v); }
  { let v: u32 = cpu.r32(0x72e258u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdba28u32, v); }
  { let v: u32 = cpu.r32(0x72d8c8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbb90u32, v); }
  { let v: u32 = cpu.r32(0x72dd24u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba24u32, v); }
  { let v: u32 = cpu.r32(0x72d75cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbb9cu32, v); }
  { let v: u32 = cpu.r32(0x72d740u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc64u32, v); }
  { let v: u32 = cpu.r32(0x72e1b8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8a4u32, v); }
  { let v: u32 = cpu.r32(0x72d8b0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb704u32, v); }
  { let v: u32 = cpu.r32(0x72d8a4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb780u32, v); }
  { let v: u32 = cpu.r32(0x72d718u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb858u32, v); }
  { let v: u32 = cpu.r32(0x72e158u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb854u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb8dcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb68u32, v); }
  { let v: u32 = cpu.r32(0x72e294u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x72e298u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x72e2a0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb96cu32, v); }
  { let v: u32 = cpu.r32(0x72e2a4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb910u32, v); }
  { let v: u32 = cpu.r32(0x72d8b4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb920u32, v); }
  { let v: u32 = cpu.r32(0x72d8acu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb92cu32, v); }
  { let v: u32 = cpu.r32(0x72d89cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba44u32, v); }
  { let v: u32 = cpu.r32(0x72d894u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba3cu32, v); }
  { let v: u32 = cpu.r32(0x72d888u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdba38u32, v); }
  { let v: u32 = cpu.r32(0x72d774u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba34u32, v); }
  { let v: u32 = cpu.r32(0x72d884u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbf0u32, v); }
  { let v: u32 = cpu.r32(0x72d76cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb8acu32, v); }
  { let v: u32 = cpu.r32(0x72dcfcu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbbe8u32, v); }
  { let v: u32 = cpu.r32(0x72e19cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb898u32, v); }
  { let v: u32 = cpu.r32(0x72e1a8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb8b4u32, v); }
  { let v: u32 = cpu.r32(0x72d744u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba40u32, v); }
  { let v: u32 = cpu.r32(0x72e16cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba10u32, v); }
  { let v: u32 = cpu.r32(0x72dd10u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb89cu32, v); }
  { let v: u32 = cpu.r32(0x72e160u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbbb4u32, v); }
  { let v: u32 = cpu.r32(0x72dd18u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb838u32, v); }
  { let v: u32 = cpu.r32(0x72e168u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbbacu32, v); }
  { let v: u32 = cpu.r32(0x72dd0cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb824u32, v); }
  { let v: u32 = cpu.r32(0x72e178u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbc0u32, v); }
  { let v: u32 = cpu.r32(0x72dd04u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb82cu32, v); }
  { let v: u32 = cpu.r32(0x72e150u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc8cu32, v); }
  { let v: u32 = cpu.r32(0x72dcecu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb81cu32, v); }
  { let v: u32 = cpu.r32(0x72d8c0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbca8u32, v); }
  { let v: u32 = cpu.r32(0x72e230u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb7b4u32, v); }
  { let v: u32 = cpu.r32(0x72d6dcu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9b4u32, v); }
  { let v: u32 = cpu.r32(0x72d794u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb918u32, v); }
  { let v: u32 = cpu.r32(0x72e380u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc40u32, v); }
  { let v: u32 = cpu.r32(0x72e314u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb724u32, v); }
  { let v: u32 = cpu.r32(0x72e14cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb7a4u32, v); }
  { let v: u32 = cpu.r32(0x72e154u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb738u32, v); }
  { let v: u32 = cpu.r32(0x72dcdcu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc2cu32, v); }
  { let v: u32 = cpu.r32(0x72dcd4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc24u32, v); }
  { let v: u32 = cpu.r32(0x72e2b8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc30u32, v); }
  { let v: u32 = cpu.r32(0x72d78cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc38u32, v); }
  { let v: u32 = cpu.r32(0x72d830u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbae4u32, v); }
  { let v: u32 = cpu.r32(0x72e144u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba80u32, v); }
  { let v: u32 = cpu.r32(0x72d71cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb91cu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb8c4u32, v); }
  { let v: u32 = cpu.r32(0x72d840u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x72d6b8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc0cu32, v); }
  { let v: u32 = cpu.r32(0x72d82cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbae0u32, v); }
  { let v: u32 = cpu.r32(0x72e164u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb83cu32, v); }
  { let v: u32 = cpu.r32(0x72dd08u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbadcu32, v); }
  { let v: u32 = cpu.r32(0x72d780u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7d8u32, v); }
  { let v: u32 = cpu.r32(0x72d8c4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc60u32, v); }
  { let v: u32 = cpu.r32(0x72d728u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba54u32, v); }
  { let v: u32 = cpu.r32(0x72d80cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb778u32, v); }
  { let v: u32 = cpu.r32(0x72dcd0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb8b0u32, v); }
  { let v: u32 = cpu.r32(0x72d7d4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb93cu32, v); }
  { let v: u32 = cpu.r32(0x72dce4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb958u32, v); }
  { let v: u32 = cpu.r32(0x72d7f4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb78cu32, v); }
  { let v: u32 = cpu.r32(0x72dcf4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb954u32, v); }
  { let v: u32 = cpu.r32(0x72d800u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb798u32, v); }
  { let v: u32 = cpu.r32(0x72e1d4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb964u32, v); }
  { let v: u32 = cpu.r32(0x72d848u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb7a0u32, v); }
  { let v: u32 = cpu.r32(0x72dce0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8c0u32, v); }
  { let v: u32 = cpu.r32(0x72d804u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb728u32, v); }
  { let v: u32 = cpu.r32(0x72dcf0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb968u32, v); }
  { let v: u32 = cpu.r32(0x72d818u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb79cu32, v); }
  { let v: u32 = cpu.r32(0x72e1ccu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb960u32, v); }
  { let v: u32 = cpu.r32(0x72d824u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb7a8u32, v); }
  { let v: u32 = cpu.r32(0x72e1e8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb978u32, v); }
  { let v: u32 = cpu.r32(0x72d84cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb754u32, v); }
  { let v: u32 = cpu.r32(0x72dce8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb8c8u32, v); }
  { let v: u32 = cpu.r32(0x72d828u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb740u32, v); }
  { let v: u32 = cpu.r32(0x72e1c4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb97cu32, v); }
  { let v: u32 = cpu.r32(0x72d838u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb750u32, v); }
  { let v: u32 = cpu.r32(0x72e1e0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb974u32, v); }
  { let v: u32 = cpu.r32(0x72d83cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb75cu32, v); }
  { let v: u32 = cpu.r32(0x72e1f8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb984u32, v); }
  { let v: u32 = cpu.r32(0x72d86cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb774u32, v); }
  { let v: u32 = cpu.r32(0x72dd14u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb8d4u32, v); }
  { let v: u32 = cpu.r32(0x72e18cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb700u32, v); }
  { let v: u32 = cpu.r32(0x72d87cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7acu32, v); }
  { let v: u32 = cpu.r32(0x72d6c8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb758u32, v); }
  { let v: u32 = cpu.r32(0x72d85cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb7b0u32, v); }
  { let v: u32 = cpu.r32(0x72d714u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb710u32, v); }
  { let v: u32 = cpu.r32(0x72d864u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb7b8u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb718u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7dcu32, v); }
  { let v: u32 = cpu.r32(0x72d700u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x72d890u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x72d810u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb790u32, v); }
  { let v: u32 = cpu.r32(0xcdb7f0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb7d0u32, v); }
  { let v: u32 = cpu.r32(0x72e26cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb76cu32, v); }
  { let v: u32 = cpu.r32(0x72e264u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdba50u32, v); }
  { let v: u32 = cpu.r32(0x72d7b0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb730u32, v); }
  { let v: u32 = cpu.r32(0x72d7a4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb72cu32, v); }
  { let v: u32 = cpu.r32(0x72dcd8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb868u32, v); }
  { let v: u32 = cpu.r32(0x72e15cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb870u32, v); }
  { let v: u32 = cpu.r32(0x72d808u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb98u32, v); }
  { let v: u32 = cpu.r32(0x72dd28u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb828u32, v); }
  { let v: u32 = cpu.r32(0x72d814u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbbb0u32, v); }
  { let v: u32 = cpu.r32(0x72d664u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb8d0u32, v); }
  { let v: u32 = cpu.r32(0x72d7fcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb8a0u32, v); }
  { let v: u32 = cpu.r32(0x72d698u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb8f4u32, v); }
  { let v: u32 = cpu.r32(0x72d7f8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbcacu32, v); }
  { let v: u32 = cpu.r32(0x72d6acu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdba1cu32, v); }
  { let v: u32 = cpu.r32(0x72d7e8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbcb8u32, v); }
  { let v: u32 = cpu.r32(0x72d6c4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9ecu32, v); }
  { let v: u32 = cpu.r32(0x72d7c0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc88u32, v); }
  { let v: u32 = cpu.r32(0x72d6fcu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba08u32, v); }
  { let v: u32 = cpu.r32(0x72d7ecu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc6cu32, v); }
  { let v: u32 = cpu.r32(0x72d6bcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb994u32, v); }
  { let v: u32 = cpu.r32(0x72d7e4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbcb0u32, v); }
  { let v: u32 = cpu.r32(0x72d660u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba00u32, v); }
  { let v: u32 = cpu.r32(0x72d7dcu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc90u32, v); }
  { let v: u32 = cpu.r32(0x72d674u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb9c4u32, v); }
  { let v: u32 = cpu.r32(0x72d7b8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbca0u32, v); }
  { let v: u32 = cpu.r32(0x72d710u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb9d4u32, v); }
  { let v: u32 = cpu.r32(0x72d7e0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc7cu32, v); }
  { let v: u32 = cpu.r32(0x72d66cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbb08u32, v); }
  { let v: u32 = cpu.r32(0x72d7d8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc84u32, v); }
  { let v: u32 = cpu.r32(0x72d678u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb9ccu32, v); }
  { let v: u32 = cpu.r32(0x72d7c8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbca4u32, v); }
  { let v: u32 = cpu.r32(0x72d688u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb9a8u32, v); }
  { let v: u32 = cpu.r32(0x72d7b4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc74u32, v); }
  { let v: u32 = cpu.r32(0x72d6d0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9bcu32, v); }
  { let v: u32 = cpu.r32(0x72d7d0u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc50u32, v); }
  { let v: u32 = cpu.r32(0x72d684u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbad8u32, v); }
  { let v: u32 = cpu.r32(0x72d7c4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc94u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb9acu32, v); }
  { let v: u32 = cpu.r32(0x72d6f0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x72d7bcu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc78u32, v); }
  { let v: u32 = cpu.r32(0x72d708u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb98cu32, v); }
  { let v: u32 = cpu.r32(0x72d798u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc80u32, v); }
  { let v: u32 = cpu.r32(0x72d6e4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb9a4u32, v); }
  { let v: u32 = cpu.r32(0x72d730u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbc5cu32, v); }
  { let v: u32 = cpu.r32(0x72e218u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbabcu32, v); }
  { let v: u32 = cpu.r32(0x72e354u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb930u32, v); }
  { let v: u32 = cpu.r32(0x72e368u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb768u32, v); }
  { let v: u32 = cpu.r32(0x72e30cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbbecu32, v); }
  { let v: u32 = cpu.r32(0x72e240u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb770u32, v); }
  { let v: u32 = cpu.r32(0x72d750u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbba8u32, v); }
  { let v: u32 = cpu.r32(0x72e23cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb71cu32, v); }
  { let v: u32 = cpu.r32(0x72d6e0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbae8u32, v); }
  { let v: u32 = cpu.r32(0x72e208u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb788u32, v); }
  { let v: u32 = cpu.r32(0x72d6ccu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbab4u32, v); }
  { let v: u32 = cpu.r32(0x72e200u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb784u32, v); }
  { let v: u32 = cpu.r32(0x72e254u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbac8u32, v); }
  { let v: u32 = cpu.r32(0x72d6ecu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb900u32, v); }
  { let v: u32 = cpu.r32(0x72dd20u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb904u32, v); }
  { let v: u32 = cpu.r32(0x72d6f8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9f8u32, v); }
  { let v: u32 = cpu.r32(0x72dd1cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb7c8u32, v); }
  { let v: u32 = cpu.r32(0x72e25cu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb9fcu32, v); }
  { let v: u32 = cpu.r32(0x72e260u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb7e0u32, v); }
  { let v: u32 = cpu.r32(0x72d858u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdba90u32, v); }
  { let v: u32 = cpu.r32(0x72d854u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdba98u32, v); }
  { let v: u32 = cpu.r32(0x72d694u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9e0u32, v); }
  { let v: u32 = cpu.r32(0x72e1c8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb9e8u32, v); }
  { let v: u32 = cpu.r32(0x72d690u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbc08u32, v); }
  { let v: u32 = cpu.r32(0x72e1bcu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba0cu32, v); }
  { let v: u32 = cpu.r32(0x72e334u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbc10u32, v); }
  { let v: u32 = cpu.r32(0x72e1a4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb9f4u32, v); }
  { let v: u32 = cpu.r32(0x72e33cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbd8u32, v); }
  { let v: u32 = cpu.r32(0x72e174u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb9d0u32, v); }
  { let v: u32 = cpu.r32(0x72e330u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbbe4u32, v); }
  { let v: u32 = cpu.r32(0x72e1a0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb988u32, v); }
  { let v: u32 = cpu.r32(0x72e32cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbbd4u32, v); }
  { let v: u32 = cpu.r32(0x72e194u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb9f0u32, v); }
  { let v: u32 = cpu.r32(0x72e324u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbe0u32, v); }
  { let v: u32 = cpu.r32(0x72e17cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb9dcu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbbccu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9b0u32, v); }
  { let v: u32 = cpu.r32(0x72e31cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x72e148u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x72e328u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbba4u32, v); }
  { let v: u32 = cpu.r32(0x72e188u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbafcu32, v); }
  { let v: u32 = cpu.r32(0x72e350u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbbc8u32, v); }
  { let v: u32 = cpu.r32(0x72e184u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdb9c8u32, v); }
  { let v: u32 = cpu.r32(0x72e344u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdbbd0u32, v); }
  { let v: u32 = cpu.r32(0x72e170u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdb9b8u32, v); }
  { let v: u32 = cpu.r32(0x72e310u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbbf8u32, v); }
  { let v: u32 = cpu.r32(0x72e140u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb998u32, v); }
  { let v: u32 = cpu.r32(0x72d834u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcdbba0u32, v); }
  { let v: u32 = cpu.r32(0x72d758u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcdbad0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcdb7f4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcdba8cu32, v); }
  pc = 0x468f9c; continue;
 }
 0x468f9c => {
  { let v: u32 = cpu.add32(cpu.esp, 0x404u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00468fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x468fb0); }
 let mut pc: u32 = 0x468fb0;
 loop { match pc {
 0x468fb0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5694u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x468fc0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e284u32); cpu.push(0x468fd3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00468fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x468fe0); }
 let mut pc: u32 = 0x468fe0;
 loop { match pc {
 0x468fe0 => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f56a0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469000); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72d880u32); cpu.push(0x46900f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469020); }
 let mut pc: u32 = 0x469020;
 loop { match pc {
 0x469020 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f56bcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469030); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcdbaf8u32); cpu.push(0x469048); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469050); }
 let mut pc: u32 = 0x469050;
 loop { match pc {
 0x469050 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f56d4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469060); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e338u32); cpu.push(0x46906e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469080); }
 let mut pc: u32 = 0x469080;
 loop { match pc {
 0x469080 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x46908b); f_004690b0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f56e4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46909c); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72d778u32); cpu.push(0x4690a6); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004690b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4690b0); }
 let mut pc: u32 = 0x4690b0;
 loop { match pc {
 0x4690b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4u32); }
  if !cpu.zf { pc = 0x4690eb; continue; }
  pc = 0x4690b9; continue;
 }
 0x4690b9 => {
  { let v: u32 = cpu.r32(0x4f5780u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f5784u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5788u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd40u32, v); }
  { let v: u8 = cpu.r8(0x4f578cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x72dd44u32, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x72dd4cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x72dd48u32, v); }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4690eb => {
  { cpu.sub32(cpu.eax, 0x5u32); }
  if !cpu.zf { pc = 0x469132; continue; }
  pc = 0x4690f0; continue;
 }
 0x4690f0 => {
  { let v: u32 = cpu.r32(0x4f576cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5770u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4f5774u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x72dd40u32, v); }
  { let v: u32 = cpu.r32(0x4f5778u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x72dd44u32, v); }
  { let v: u16 = cpu.r16(0x4f577cu32); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd48u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x72dd4cu32, v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x72dd50u32, v); }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469132 => {
  { cpu.sub32(cpu.eax, 0x6u32); }
  if !cpu.zf { pc = 0x469169; continue; }
  pc = 0x469137; continue;
 }
 0x469137 => {
  { let v: u32 = cpu.r32(0x4f575cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f5760u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5764u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd40u32, v); }
  { let v: u32 = cpu.r32(0x4f5768u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x72dd44u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd4cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x72dd48u32, v); }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469169 => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if !cpu.zf { pc = 0x469196; continue; }
  pc = 0x46916e; continue;
 }
 0x46916e => {
  { let v: u8 = cpu.r8(0x4f5758u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x4f5750u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5754u32); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x72dd48u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x72dd40u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x72dd44u32, v); }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469196 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if !cpu.zf { pc = 0x4691d1; continue; }
  pc = 0x46919b; continue;
 }
 0x46919b => {
  { let v: u32 = cpu.r32(0x4f5740u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5748u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f5744u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x72dd40u32, v); }
  { let v: u16 = cpu.r16(0x4f574cu32); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd48u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x72dd44u32, v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x72dd4cu32, v); }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4691d1 => {
  { cpu.sub32(cpu.eax, 0x9u32); }
  if !cpu.zf { pc = 0x46920c; continue; }
  pc = 0x4691d6; continue;
 }
 0x4691d6 => {
  { let v: u32 = cpu.r32(0x4f5734u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4f5738u32); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x4f573cu32); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x72dd40u32, v); }
  { let v: u8 = cpu.r8(0x4f573eu32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd44u32, v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x72dd48u32, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x72dd4au32, v); }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46920c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46923a; continue; }
  pc = 0x469210; continue;
 }
 0x469210 => {
  { let v: u32 = cpu.r32(0x4f5728u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f572cu32); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x4f5730u32); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd40u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x72dd44u32, v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x72dd48u32, v); }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46923a => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x469267; continue; }
  pc = 0x46923f; continue;
 }
 0x46923f => {
  { let v: u32 = cpu.r32(0x4f571cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f5720u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4f5724u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd40u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x72dd44u32, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x72dd48u32, v); }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x469267 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x4692a0; continue; }
  pc = 0x46926c; continue;
 }
 0x46926c => {
  { let v: u32 = cpu.r32(0x4f570cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f5710u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5714u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd40u32, v); }
  { let v: u16 = cpu.r16(0x4f5718u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x72dd44u32, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x72dd4cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x72dd48u32, v); }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4692a0 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x4692d9; continue; }
  pc = 0x4692a5; continue;
 }
 0x4692a5 => {
  { let v: u32 = cpu.r32(0x4f56fcu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5704u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f5700u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x72dd40u32, v); }
  { let v: u8 = cpu.r8(0x4f5708u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x72dd48u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x72dd44u32, v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x72dd4cu32, v); }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4692d9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4f56f4u32; cpu.push(v); }
  { let v = 0x72dd40u32; cpu.push(v); }
  cpu.push(0x4692e9); f_004c20ee(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x72dd40u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469300); }
 let mut pc: u32 = 0x469300;
 loop { match pc {
 0x469300 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4f5790u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46931c); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x72d878u32); cpu.push(0x469327); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469330); }
 let mut pc: u32 = 0x469330;
 loop { match pc {
 0x469330 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f57acu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469340); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e274u32); cpu.push(0x46936c); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(32);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469370); }
 let mut pc: u32 = 0x469370;
 loop { match pc {
 0x469370 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x100u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ebp, 0x303u32); }
  { let v = cpu.edi; cpu.push(v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x469446; continue; }
  pc = 0x46938d; continue;
 }
 0x46938d => {
  if cpu.zf { pc = 0x46942b; continue; }
  pc = 0x469393; continue;
 }
 0x469393 => {
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  if cpu.zf { pc = 0x46940c; continue; }
  pc = 0x46939a; continue;
 }
 0x46939a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4693df; continue; }
  pc = 0x46939d; continue;
 }
 0x46939d => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x301u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x469457; continue; }
  pc = 0x4693a8; continue;
 }
 0x4693a8 => {
  { let v: u32 = cpu.r32(0x4f5830u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f5834u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5838u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x4f583cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x94u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x98u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  pc = 0x4694f2; continue;
 }
 0x4693df => {
  { let v: u32 = cpu.r32(0x4f5828u32); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x4f582cu32); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.r8(0x4f582eu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x94u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x96u32.wrapping_add(cpu.esp), v); }
  pc = 0x4694f2; continue;
 }
 0x46940c => {
  { let v: u32 = cpu.r32(0x4f5820u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5824u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x94u32.wrapping_add(cpu.esp), v); }
  pc = 0x4694f2; continue;
 }
 0x46942b => {
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x4f5808u32; cpu.esi = v; }
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.movs(4, true); }
  { cpu.movs(2, false); }
  { cpu.movs(1, false); }
  pc = 0x4694f2; continue;
 }
 0x469446 => {
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x304u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4694bf; continue; }
  pc = 0x46944f; continue;
 }
 0x46944f => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x46948a; continue; }
  pc = 0x469454; continue;
 }
 0x469454 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x469472; continue; }
  pc = 0x469457; continue;
 }
 0x469457 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x94u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4f56f4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46946a); f_004c20ee(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x4694f2; continue;
 }
 0x469472 => {
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x4f57f0u32; cpu.esi = v; }
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.movs(4, true); }
  { cpu.movs(2, false); }
  { cpu.movs(1, false); }
  pc = 0x4694f2; continue;
 }
 0x46948a => {
  { let v: u32 = cpu.r32(0x4f57e0u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f57e4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4f57e8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x4f57ecu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x94u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x98u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  pc = 0x4694f2; continue;
 }
 0x4694bf => {
  { let v: u32 = cpu.r32(0x4f57d0u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4f57d4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f57d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x4f57dcu32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x94u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x98u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x9cu32.wrapping_add(cpu.esp), v); }
  pc = 0x4694f2; continue;
 }
 0x4694f2 => {
  { let v: u32 = cpu.r32(0x118u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x303u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46959c; continue; }
  pc = 0x469505; continue;
 }
 0x469505 => {
  if cpu.zf { pc = 0x469584; continue; }
  pc = 0x469507; continue;
 }
 0x469507 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x0u32); cpu.eax = v; }
  if cpu.zf { pc = 0x46956b; continue; }
  pc = 0x46950e; continue;
 }
 0x46950e => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x469547; continue; }
  pc = 0x469511; continue;
 }
 0x469511 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x301u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x4695ad; continue; }
  pc = 0x46951c; continue;
 }
 0x46951c => {
  { let v: u32 = cpu.r32(0x4f5830u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f5834u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5838u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x4f583cu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x469627; continue;
 }
 0x469547 => {
  { let v: u32 = cpu.r32(0x4f5828u32); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x4f582cu32); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.r8(0x4f582eu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x16u32.wrapping_add(cpu.esp), v); }
  pc = 0x469627; continue;
 }
 0x46956b => {
  { let v: u32 = cpu.r32(0x4f5820u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f5824u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x469627; continue;
 }
 0x469584 => {
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x4f5808u32; cpu.esi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.movs(4, true); }
  { cpu.movs(2, false); }
  { cpu.movs(1, false); }
  pc = 0x469627; continue;
 }
 0x46959c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x304u32); cpu.eax = v; }
  if cpu.zf { pc = 0x469600; continue; }
  pc = 0x4695a5; continue;
 }
 0x4695a5 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x4695d7; continue; }
  pc = 0x4695aa; continue;
 }
 0x4695aa => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x4695c2; continue; }
  pc = 0x4695ad; continue;
 }
 0x4695ad => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x4f56f4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4695bd); f_004c20ee(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x469627; continue;
 }
 0x4695c2 => {
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x4f57f0u32; cpu.esi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { cpu.movs(4, true); }
  { cpu.movs(2, false); }
  { cpu.movs(1, false); }
  pc = 0x469627; continue;
 }
 0x4695d7 => {
  { let v: u32 = cpu.r32(0x4f57e0u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4f57e4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4f57e8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x4f57ecu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x469627; continue;
 }
 0x469600 => {
  { let v: u32 = cpu.r32(0x4f57d0u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4f57d4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4f57d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x4f57dcu32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x469627; continue;
 }
 0x469627 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x4f57b8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x469645); f_004c2b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x72d88cu32); cpu.push(0x469650); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x100u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469660); }
 let mut pc: u32 = 0x469660;
 loop { match pc {
 0x469660 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f5840u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469676); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72e1d8u32); cpu.push(0x469680); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469690); }
 let mut pc: u32 = 0x469690;
 loop { match pc {
 0x469690 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5854u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4696a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d898u32); cpu.push(0x4696b8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004696c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4696c0); }
 let mut pc: u32 = 0x4696c0;
 loop { match pc {
 0x4696c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f58c8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4696d6); f_004c2b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.esi, 0x4000u32); }
  if cpu.zf { pc = 0x4696f5; continue; }
  pc = 0x4696e1; continue;
 }
 0x4696e1 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.ecx = v; }
  { let v = 0x4f58b0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4696f2); f_004c2b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x4696f5; continue;
 }
 0x4696f5 => {
  { cpu.and32(cpu.esi, 0x100u32); }
  if cpu.zf { pc = 0x469711; continue; }
  pc = 0x4696fd; continue;
 }
 0x4696fd => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.edx = v; }
  { let v = 0x4f5898u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x46970e); f_004c2b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x469711; continue;
 }
 0x469711 => {
  { cpu.and32(cpu.esi, 0x400u32); }
  if cpu.zf { pc = 0x46972c; continue; }
  pc = 0x469719; continue;
 }
 0x469719 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5880u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469729); f_004c2b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x46972c; continue;
 }
 0x46972c => {
  { cpu.and32(cpu.esi, 0x200u32); }
  if cpu.zf { pc = 0x469748; continue; }
  pc = 0x469734; continue;
 }
 0x469734 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.ecx = v; }
  { let v = 0x4f5868u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x469745); f_004c2b00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x469748; continue;
 }
 0x469748 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.edx = v; }
  { let v = 0x4f5864u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x469759); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72e300u32); cpu.push(0x469763); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469770); }
 let mut pc: u32 = 0x469770;
 loop { match pc {
 0x469770 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f58dcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469780); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d6a4u32); cpu.push(0x46979d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004697a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4697a0); }
 let mut pc: u32 = 0x4697a0;
 loop { match pc {
 0x4697a0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f58ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4697b0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d8b8u32); cpu.push(0x4697cd); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004697d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4697d0); }
 let mut pc: u32 = 0x4697d0;
 loop { match pc {
 0x4697d0 => {
  { let v = cpu.rf64(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x4f58fcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4697ea); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d73cu32); cpu.push(0x4697fd); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469800); }
 let mut pc: u32 = 0x469800;
 loop { match pc {
 0x469800 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5910u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469810); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e280u32); cpu.push(0x46981e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469830); }
 let mut pc: u32 = 0x469830;
 loop { match pc {
 0x469830 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f5920u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469846); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72e2d0u32); cpu.push(0x469850); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469860); }
 let mut pc: u32 = 0x469860;
 loop { match pc {
 0x469860 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5938u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469870); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d67cu32); cpu.push(0x469883); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469890); }
 let mut pc: u32 = 0x469890;
 loop { match pc {
 0x469890 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5948u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4698a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e198u32); cpu.push(0x4698b8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004698c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4698c0); }
 let mut pc: u32 = 0x4698c0;
 loop { match pc {
 0x4698c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5954u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4698d0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e37cu32); cpu.push(0x4698de); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004698f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4698f0); }
 let mut pc: u32 = 0x4698f0;
 loop { match pc {
 0x4698f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5960u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469900); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e1b4u32); cpu.push(0x469927); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469930); }
 let mut pc: u32 = 0x469930;
 loop { match pc {
 0x469930 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f596cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469940); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e358u32); cpu.push(0x46994e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469960); }
 let mut pc: u32 = 0x469960;
 loop { match pc {
 0x469960 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5978u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469970); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e1b0u32); cpu.push(0x469988); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469990); }
 let mut pc: u32 = 0x469990;
 loop { match pc {
 0x469990 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5984u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4699a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e364u32); cpu.push(0x4699ae); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004699c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4699c0); }
 let mut pc: u32 = 0x4699c0;
 loop { match pc {
 0x4699c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5990u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4699d0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e1e4u32); cpu.push(0x4699e8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004699f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4699f0); }
 let mut pc: u32 = 0x4699f0;
 loop { match pc {
 0x4699f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f599cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469a00); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e2c8u32); cpu.push(0x469a0e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469a20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469a20); }
 let mut pc: u32 = 0x469a20;
 loop { match pc {
 0x469a20 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f59a8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469a30); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e1dcu32); cpu.push(0x469a48); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469a50); }
 let mut pc: u32 = 0x469a50;
 loop { match pc {
 0x469a50 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f59b4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469a60); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e308u32); cpu.push(0x469a6e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469a80); }
 let mut pc: u32 = 0x469a80;
 loop { match pc {
 0x469a80 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f59c0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469a90); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e2fcu32); cpu.push(0x469aa8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469ab0); }
 let mut pc: u32 = 0x469ab0;
 loop { match pc {
 0x469ab0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f59ccu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469ac0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d770u32); cpu.push(0x469ace); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469ae0); }
 let mut pc: u32 = 0x469ae0;
 loop { match pc {
 0x469ae0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f59dcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469af0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e304u32); cpu.push(0x469b08); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469b10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469b10); }
 let mut pc: u32 = 0x469b10;
 loop { match pc {
 0x469b10 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f59e8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469b20); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d738u32); cpu.push(0x469b2e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469b40); }
 let mut pc: u32 = 0x469b40;
 loop { match pc {
 0x469b40 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f59f8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469b50); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e2f4u32); cpu.push(0x469b68); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469b70); }
 let mut pc: u32 = 0x469b70;
 loop { match pc {
 0x469b70 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5a04u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469b80); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d724u32); cpu.push(0x469b8e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469ba0); }
 let mut pc: u32 = 0x469ba0;
 loop { match pc {
 0x469ba0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5a14u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469bb0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e1acu32); cpu.push(0x469bcd); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469bd0); }
 let mut pc: u32 = 0x469bd0;
 loop { match pc {
 0x469bd0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5a20u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469be0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e360u32); cpu.push(0x469bee); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469c00); }
 let mut pc: u32 = 0x469c00;
 loop { match pc {
 0x469c00 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5a2cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469c10); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e1f0u32); cpu.push(0x469c41); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(36);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469c50); }
 let mut pc: u32 = 0x469c50;
 loop { match pc {
 0x469c50 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5a38u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469c60); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e2c4u32); cpu.push(0x469c6e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469c80); }
 let mut pc: u32 = 0x469c80;
 loop { match pc {
 0x469c80 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x4f5a44u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469cb8); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e1ecu32); cpu.push(0x469cd5); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469ce0); }
 let mut pc: u32 = 0x469ce0;
 loop { match pc {
 0x469ce0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x4f5a60u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469d18); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72e2dcu32); cpu.push(0x469d22); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469d30); }
 let mut pc: u32 = 0x469d30;
 loop { match pc {
 0x469d30 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5a7cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469d40); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e1f4u32); cpu.push(0x469d5d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469d60); }
 let mut pc: u32 = 0x469d60;
 loop { match pc {
 0x469d60 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5a88u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469d70); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e2acu32); cpu.push(0x469d7e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469d90); }
 let mut pc: u32 = 0x469d90;
 loop { match pc {
 0x469d90 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5a94u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469da0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e180u32); cpu.push(0x469dbd); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469dc0); }
 let mut pc: u32 = 0x469dc0;
 loop { match pc {
 0x469dc0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5aa0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469dd0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e270u32); cpu.push(0x469dde); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469df0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469df0); }
 let mut pc: u32 = 0x469df0;
 loop { match pc {
 0x469df0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5a14u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469e00); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e1acu32); cpu.push(0x469e1d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469e20); }
 let mut pc: u32 = 0x469e20;
 loop { match pc {
 0x469e20 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5aacu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469e30); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d720u32); cpu.push(0x469e3e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469e50); }
 let mut pc: u32 = 0x469e50;
 loop { match pc {
 0x469e50 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5abcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469e60); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e2f8u32); cpu.push(0x469e7d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469e80); }
 let mut pc: u32 = 0x469e80;
 loop { match pc {
 0x469e80 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5ac8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469e90); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d70cu32); cpu.push(0x469e9e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469eb0); }
 let mut pc: u32 = 0x469eb0;
 loop { match pc {
 0x469eb0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5ad8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469ec0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e278u32); cpu.push(0x469edd); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469ee0); }
 let mut pc: u32 = 0x469ee0;
 loop { match pc {
 0x469ee0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5ae4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469ef0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d6e8u32); cpu.push(0x469efe); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469f10); }
 let mut pc: u32 = 0x469f10;
 loop { match pc {
 0x469f10 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5af4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469f20); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e220u32); cpu.push(0x469f3d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469f40); }
 let mut pc: u32 = 0x469f40;
 loop { match pc {
 0x469f40 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5b04u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469f50); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d77cu32); cpu.push(0x469f63); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00469f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x469f70); }
 let mut pc: u32 = 0x469f70;
 loop { match pc {
 0x469f70 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffec00u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x469fc1; continue; }
  pc = 0x469f82; continue;
 }
 0x469f82 => {
  pc = cpu.r32(0x469ff8u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x469f89 => {
  { let v: u32 = 0x4f5bb0u32; cpu.eax = v; }
  pc = 0x469fc6; continue;
 }
 0x469f90 => {
  { let v: u32 = 0x4f5b9cu32; cpu.eax = v; }
  pc = 0x469fc6; continue;
 }
 0x469f97 => {
  { let v: u32 = 0x4f5b90u32; cpu.eax = v; }
  pc = 0x469fc6; continue;
 }
 0x469f9e => {
  { let v: u32 = 0x4f5b7cu32; cpu.eax = v; }
  pc = 0x469fc6; continue;
 }
 0x469fa5 => {
  { let v: u32 = 0x4f5b74u32; cpu.eax = v; }
  pc = 0x469fc6; continue;
 }
 0x469fac => {
  { let v: u32 = 0x4f5b64u32; cpu.eax = v; }
  pc = 0x469fc6; continue;
 }
 0x469fb3 => {
  { let v: u32 = 0x4f5b58u32; cpu.eax = v; }
  pc = 0x469fc6; continue;
 }
 0x469fba => {
  { let v: u32 = 0x4f5b4cu32; cpu.eax = v; }
  pc = 0x469fc6; continue;
 }
 0x469fc1 => {
  { let v: u32 = 0x4f5b3cu32; cpu.eax = v; }
  pc = 0x469fc6; continue;
 }
 0x469fc6 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4f5b18u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x469fe1); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x72d79cu32); cpu.push(0x469ff2); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a030); }
 let mut pc: u32 = 0x46a030;
 loop { match pc {
 0x46a030 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5bb8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a040); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d7f0u32); cpu.push(0x46a062); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a070); }
 let mut pc: u32 = 0x46a070;
 loop { match pc {
 0x46a070 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5bc8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a080); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e29cu32); cpu.push(0x46a0ac); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(32);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a0b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a0b0); }
 let mut pc: u32 = 0x46a0b0;
 loop { match pc {
 0x46a0b0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5bdcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a0c0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e290u32); cpu.push(0x46a0f1); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(36);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a100); }
 let mut pc: u32 = 0x46a100;
 loop { match pc {
 0x46a100 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5bf0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a110); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e238u32); cpu.push(0x46a137); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a140); }
 let mut pc: u32 = 0x46a140;
 loop { match pc {
 0x46a140 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5c08u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a150); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e214u32); cpu.push(0x46a181); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(36);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a190); }
 let mut pc: u32 = 0x46a190;
 loop { match pc {
 0x46a190 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x404u32); }
  { let v: u32 = 0x4f5c34u32; cpu.eax = v; }
  if cpu.zf { pc = 0x46a1a7; continue; }
  pc = 0x46a1a2; continue;
 }
 0x46a1a2 => {
  { let v: u32 = 0x4f38f0u32; cpu.eax = v; }
  pc = 0x46a1a7; continue;
 }
 0x46a1a7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5c20u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a1b8); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72e28cu32); cpu.push(0x46a1c2); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a1d0); }
 let mut pc: u32 = 0x46a1d0;
 loop { match pc {
 0x46a1d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5c40u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a1e0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d860u32); cpu.push(0x46a1f3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a200); }
 let mut pc: u32 = 0x46a200;
 loop { match pc {
 0x46a200 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5c50u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a210); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e288u32); cpu.push(0x46a223); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a230); }
 let mut pc: u32 = 0x46a230;
 loop { match pc {
 0x46a230 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0xfffffe00u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a27f; continue; }
  pc = 0x46a240; continue;
 }
 0x46a240 => {
  pc = cpu.r32(0x46a2a4u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x46a247 => {
  { let v: u32 = 0x4f5cc8u32; cpu.eax = v; }
  pc = 0x46a284; continue;
 }
 0x46a24e => {
  { let v: u32 = 0x4f5cbcu32; cpu.eax = v; }
  pc = 0x46a284; continue;
 }
 0x46a255 => {
  { let v: u32 = 0x4f5cb0u32; cpu.eax = v; }
  pc = 0x46a284; continue;
 }
 0x46a25c => {
  { let v: u32 = 0x4f5ca8u32; cpu.eax = v; }
  pc = 0x46a284; continue;
 }
 0x46a263 => {
  { let v: u32 = 0x4f5c9cu32; cpu.eax = v; }
  pc = 0x46a284; continue;
 }
 0x46a26a => {
  { let v: u32 = 0x4f5c90u32; cpu.eax = v; }
  pc = 0x46a284; continue;
 }
 0x46a271 => {
  { let v: u32 = 0x4f5c84u32; cpu.eax = v; }
  pc = 0x46a284; continue;
 }
 0x46a278 => {
  { let v: u32 = 0x4f5c78u32; cpu.eax = v; }
  pc = 0x46a284; continue;
 }
 0x46a27f => {
  { let v: u32 = 0x4f5b3cu32; cpu.eax = v; }
  pc = 0x46a284; continue;
 }
 0x46a284 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5c64u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a295); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72d6a0u32); cpu.push(0x46a29f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a2d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a2d0); }
 let mut pc: u32 = 0x46a2d0;
 loop { match pc {
 0x46a2d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x46a2e0; continue; }
  pc = 0x46a2d9; continue;
 }
 0x46a2d9 => {
  { let v: u32 = 0x4f5d0cu32; cpu.eax = v; }
  pc = 0x46a2ef; continue;
 }
 0x46a2e0 => {
  { cpu.sub8((cpu.ebx as u8), 0x1u8); }
  { let v: u32 = 0x4f5d04u32; cpu.eax = v; }
  if cpu.zf { pc = 0x46a2ef; continue; }
  pc = 0x46a2ea; continue;
 }
 0x46a2ea => {
  { let v: u32 = 0x4f5ce8u32; cpu.eax = v; }
  pc = 0x46a2ef; continue;
 }
 0x46a2ef => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5cd4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a300); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x72e2e0u32); cpu.push(0x46a30a); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a310); }
 let mut pc: u32 = 0x46a310;
 loop { match pc {
 0x46a310 => {
  { let v = cpu.rf64(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x4f5d18u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a334); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72dd2cu32); cpu.push(0x46a351); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a360); }
 let mut pc: u32 = 0x46a360;
 loop { match pc {
 0x46a360 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xde1u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a3b5; continue; }
  pc = 0x46a36d; continue;
 }
 0x46a36d => {
  if cpu.zf { pc = 0x46a3ae; continue; }
  pc = 0x46a36f; continue;
 }
 0x46a36f => {
  { let v: u32 = 0xfffff4bcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x9eu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a3ec; continue; }
  pc = 0x46a37c; continue;
 }
 0x46a37c => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x46a444u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x46a42cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46a38b => {
  { let v: u32 = 0x4f5ddcu32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a392 => {
  { let v: u32 = 0x4f5dccu32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a399 => {
  { let v: u32 = 0x4f5dbcu32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a3a0 => {
  { let v: u32 = 0x4f5dacu32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a3a7 => {
  { let v: u32 = 0x4f5d9cu32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a3ae => {
  { let v: u32 = 0x4f5d8cu32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a3b5 => {
  { cpu.sub32(cpu.esi, 0x8076u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a3e4; continue; }
  pc = 0x46a3bd; continue;
 }
 0x46a3bd => {
  if cpu.zf { pc = 0x46a3dd; continue; }
  pc = 0x46a3bf; continue;
 }
 0x46a3bf => {
  { cpu.sub32(cpu.esi, 0x3000u32); }
  if cpu.zf { pc = 0x46a3d6; continue; }
  pc = 0x46a3c7; continue;
 }
 0x46a3c7 => {
  { cpu.sub32(cpu.esi, 0x8074u32); }
  if !cpu.zf { pc = 0x46a3ec; continue; }
  pc = 0x46a3cf; continue;
 }
 0x46a3cf => {
  { let v: u32 = 0x4f5d7cu32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a3d6 => {
  { let v: u32 = 0x4f5d6cu32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a3dd => {
  { let v: u32 = 0x4f5d5cu32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a3e4 => {
  { cpu.sub32(cpu.esi, 0x8078u32); }
  if cpu.zf { pc = 0x46a406; continue; }
  pc = 0x46a3ec; continue;
 }
 0x46a3ec => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f56f4u32; cpu.push(v); }
  { let v = 0x72d8ccu32; cpu.push(v); }
  cpu.push(0x46a3fc); f_004c20ee(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x72d8ccu32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a406 => {
  { let v: u32 = 0x4f5d44u32; cpu.eax = v; }
  pc = 0x46a40b; continue;
 }
 0x46a40b => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4f5d30u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x46a41d); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72d764u32); cpu.push(0x46a427); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a4f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a4f0); }
 let mut pc: u32 = 0x46a4f0;
 loop { match pc {
 0x46a4f0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xde1u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a545; continue; }
  pc = 0x46a4fd; continue;
 }
 0x46a4fd => {
  if cpu.zf { pc = 0x46a53e; continue; }
  pc = 0x46a4ff; continue;
 }
 0x46a4ff => {
  { let v: u32 = 0xfffff4bcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x9eu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a57c; continue; }
  pc = 0x46a50c; continue;
 }
 0x46a50c => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x46a5d4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x46a5bcu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46a51b => {
  { let v: u32 = 0x4f5ddcu32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a522 => {
  { let v: u32 = 0x4f5dccu32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a529 => {
  { let v: u32 = 0x4f5dbcu32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a530 => {
  { let v: u32 = 0x4f5dacu32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a537 => {
  { let v: u32 = 0x4f5d9cu32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a53e => {
  { let v: u32 = 0x4f5d8cu32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a545 => {
  { cpu.sub32(cpu.esi, 0x8076u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a574; continue; }
  pc = 0x46a54d; continue;
 }
 0x46a54d => {
  if cpu.zf { pc = 0x46a56d; continue; }
  pc = 0x46a54f; continue;
 }
 0x46a54f => {
  { cpu.sub32(cpu.esi, 0x3000u32); }
  if cpu.zf { pc = 0x46a566; continue; }
  pc = 0x46a557; continue;
 }
 0x46a557 => {
  { cpu.sub32(cpu.esi, 0x8074u32); }
  if !cpu.zf { pc = 0x46a57c; continue; }
  pc = 0x46a55f; continue;
 }
 0x46a55f => {
  { let v: u32 = 0x4f5d7cu32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a566 => {
  { let v: u32 = 0x4f5d6cu32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a56d => {
  { let v: u32 = 0x4f5d5cu32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a574 => {
  { cpu.sub32(cpu.esi, 0x8078u32); }
  if cpu.zf { pc = 0x46a596; continue; }
  pc = 0x46a57c; continue;
 }
 0x46a57c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f56f4u32; cpu.push(v); }
  { let v = 0x72d8ccu32; cpu.push(v); }
  cpu.push(0x46a58c); f_004c20ee(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x72d8ccu32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a596 => {
  { let v: u32 = 0x4f5d44u32; cpu.eax = v; }
  pc = 0x46a59b; continue;
 }
 0x46a59b => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4f5de8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x46a5ad); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72e2ecu32); cpu.push(0x46a5b7); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a680); }
 let mut pc: u32 = 0x46a680;
 loop { match pc {
 0x46a680 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5e04u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a690); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d7a0u32); cpu.push(0x46a6a8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a6b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a6b0); }
 let mut pc: u32 = 0x46a6b0;
 loop { match pc {
 0x46a6b0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5e14u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a6c0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d7ccu32); cpu.push(0x46a6ce); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a6e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a6e0); }
 let mut pc: u32 = 0x46a6e0;
 loop { match pc {
 0x46a6e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffec00u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a731; continue; }
  pc = 0x46a6f2; continue;
 }
 0x46a6f2 => {
  pc = cpu.r32(0x46a774u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x46a6f9 => {
  { let v: u32 = 0x4f5bb0u32; cpu.eax = v; }
  pc = 0x46a736; continue;
 }
 0x46a700 => {
  { let v: u32 = 0x4f5b9cu32; cpu.eax = v; }
  pc = 0x46a736; continue;
 }
 0x46a707 => {
  { let v: u32 = 0x4f5b90u32; cpu.eax = v; }
  pc = 0x46a736; continue;
 }
 0x46a70e => {
  { let v: u32 = 0x4f5b7cu32; cpu.eax = v; }
  pc = 0x46a736; continue;
 }
 0x46a715 => {
  { let v: u32 = 0x4f5b74u32; cpu.eax = v; }
  pc = 0x46a736; continue;
 }
 0x46a71c => {
  { let v: u32 = 0x4f5b64u32; cpu.eax = v; }
  pc = 0x46a736; continue;
 }
 0x46a723 => {
  { let v: u32 = 0x4f5b58u32; cpu.eax = v; }
  pc = 0x46a736; continue;
 }
 0x46a72a => {
  { let v: u32 = 0x4f5b4cu32; cpu.eax = v; }
  pc = 0x46a736; continue;
 }
 0x46a731 => {
  { let v: u32 = 0x4f5b3cu32; cpu.eax = v; }
  pc = 0x46a736; continue;
 }
 0x46a736 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x46a746); f_004690b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5e24u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a75a); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x72e318u32); cpu.push(0x46a76b); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a7a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a7a0); }
 let mut pc: u32 = 0x46a7a0;
 loop { match pc {
 0x46a7a0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5e48u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a7b0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dd00u32); cpu.push(0x46a7d2); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a7e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a7e0); }
 let mut pc: u32 = 0x46a7e0;
 loop { match pc {
 0x46a7e0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5e58u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a7f0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d69cu32); cpu.push(0x46a7fe); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a810); }
 let mut pc: u32 = 0x46a810;
 loop { match pc {
 0x46a810 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5e64u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a820); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e35cu32); cpu.push(0x46a833); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a840); }
 let mut pc: u32 = 0x46a840;
 loop { match pc {
 0x46a840 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5e78u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46a850); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d72cu32); cpu.push(0x46a85e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046a870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46a870); }
 let mut pc: u32 = 0x46a870;
 loop { match pc {
 0x46a870 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xde1u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a8c5; continue; }
  pc = 0x46a87d; continue;
 }
 0x46a87d => {
  if cpu.zf { pc = 0x46a8be; continue; }
  pc = 0x46a87f; continue;
 }
 0x46a87f => {
  { let v: u32 = 0xfffff4bcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x9eu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a8fc; continue; }
  pc = 0x46a88c; continue;
 }
 0x46a88c => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x46a954u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x46a93cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46a89b => {
  { let v: u32 = 0x4f5ddcu32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a8a2 => {
  { let v: u32 = 0x4f5dccu32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a8a9 => {
  { let v: u32 = 0x4f5dbcu32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a8b0 => {
  { let v: u32 = 0x4f5dacu32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a8b7 => {
  { let v: u32 = 0x4f5d9cu32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a8be => {
  { let v: u32 = 0x4f5d8cu32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a8c5 => {
  { cpu.sub32(cpu.esi, 0x8076u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46a8f4; continue; }
  pc = 0x46a8cd; continue;
 }
 0x46a8cd => {
  if cpu.zf { pc = 0x46a8ed; continue; }
  pc = 0x46a8cf; continue;
 }
 0x46a8cf => {
  { cpu.sub32(cpu.esi, 0x3000u32); }
  if cpu.zf { pc = 0x46a8e6; continue; }
  pc = 0x46a8d7; continue;
 }
 0x46a8d7 => {
  { cpu.sub32(cpu.esi, 0x8074u32); }
  if !cpu.zf { pc = 0x46a8fc; continue; }
  pc = 0x46a8df; continue;
 }
 0x46a8df => {
  { let v: u32 = 0x4f5d7cu32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a8e6 => {
  { let v: u32 = 0x4f5d6cu32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a8ed => {
  { let v: u32 = 0x4f5d5cu32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a8f4 => {
  { cpu.sub32(cpu.esi, 0x8078u32); }
  if cpu.zf { pc = 0x46a916; continue; }
  pc = 0x46a8fc; continue;
 }
 0x46a8fc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f56f4u32; cpu.push(v); }
  { let v = 0x72d8ccu32; cpu.push(v); }
  cpu.push(0x46a90c); f_004c20ee(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x72d8ccu32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a916 => {
  { let v: u32 = 0x4f5d44u32; cpu.eax = v; }
  pc = 0x46a91b; continue;
 }
 0x46a91b => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4f5e88u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x46a92d); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72d768u32); cpu.push(0x46a937); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046aa00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46aa00); }
 let mut pc: u32 = 0x46aa00;
 loop { match pc {
 0x46aa00 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xde1u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46aa55; continue; }
  pc = 0x46aa0d; continue;
 }
 0x46aa0d => {
  if cpu.zf { pc = 0x46aa4e; continue; }
  pc = 0x46aa0f; continue;
 }
 0x46aa0f => {
  { let v: u32 = 0xfffff4bcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x9eu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46aa8c; continue; }
  pc = 0x46aa1c; continue;
 }
 0x46aa1c => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x46aae4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x46aaccu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x46aa2b => {
  { let v: u32 = 0x4f5ddcu32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aa32 => {
  { let v: u32 = 0x4f5dccu32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aa39 => {
  { let v: u32 = 0x4f5dbcu32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aa40 => {
  { let v: u32 = 0x4f5dacu32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aa47 => {
  { let v: u32 = 0x4f5d9cu32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aa4e => {
  { let v: u32 = 0x4f5d8cu32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aa55 => {
  { cpu.sub32(cpu.esi, 0x8076u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x46aa84; continue; }
  pc = 0x46aa5d; continue;
 }
 0x46aa5d => {
  if cpu.zf { pc = 0x46aa7d; continue; }
  pc = 0x46aa5f; continue;
 }
 0x46aa5f => {
  { cpu.sub32(cpu.esi, 0x3000u32); }
  if cpu.zf { pc = 0x46aa76; continue; }
  pc = 0x46aa67; continue;
 }
 0x46aa67 => {
  { cpu.sub32(cpu.esi, 0x8074u32); }
  if !cpu.zf { pc = 0x46aa8c; continue; }
  pc = 0x46aa6f; continue;
 }
 0x46aa6f => {
  { let v: u32 = 0x4f5d7cu32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aa76 => {
  { let v: u32 = 0x4f5d6cu32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aa7d => {
  { let v: u32 = 0x4f5d5cu32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aa84 => {
  { cpu.sub32(cpu.esi, 0x8078u32); }
  if cpu.zf { pc = 0x46aaa6; continue; }
  pc = 0x46aa8c; continue;
 }
 0x46aa8c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x4f56f4u32; cpu.push(v); }
  { let v = 0x72d8ccu32; cpu.push(v); }
  cpu.push(0x46aa9c); f_004c20ee(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x72d8ccu32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aaa6 => {
  { let v: u32 = 0x4f5d44u32; cpu.eax = v; }
  pc = 0x46aaab; continue;
 }
 0x46aaab => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x4f5e98u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x46aabd); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x72d844u32); cpu.push(0x46aac7); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ab90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ab90); }
 let mut pc: u32 = 0x46ab90;
 loop { match pc {
 0x46ab90 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5eb4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46aba0); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72d850u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046abb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46abb0); }
 let mut pc: u32 = 0x46abb0;
 loop { match pc {
 0x46abb0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5ebcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46abc0); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72e234u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046abd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46abd0); }
 let mut pc: u32 = 0x46abd0;
 loop { match pc {
 0x46abd0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5ec8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46abe0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d6b4u32); cpu.push(0x46abf3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ac00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ac00); }
 let mut pc: u32 = 0x46ac00;
 loop { match pc {
 0x46ac00 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5ed8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ac10); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d74cu32); cpu.push(0x46ac1e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ac30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ac30); }
 let mut pc: u32 = 0x46ac30;
 loop { match pc {
 0x46ac30 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5ee8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ac40); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d874u32); cpu.push(0x46ac4e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ac60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ac60); }
 let mut pc: u32 = 0x46ac60;
 loop { match pc {
 0x46ac60 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5ef8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ac70); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d734u32); cpu.push(0x46ac7e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ac90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ac90); }
 let mut pc: u32 = 0x46ac90;
 loop { match pc {
 0x46ac90 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5f08u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46aca0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d870u32); cpu.push(0x46acbd); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046acc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46acc0); }
 let mut pc: u32 = 0x46acc0;
 loop { match pc {
 0x46acc0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5f18u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46acd0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d760u32); cpu.push(0x46acde); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046acf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46acf0); }
 let mut pc: u32 = 0x46acf0;
 loop { match pc {
 0x46acf0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5f28u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ad00); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d868u32); cpu.push(0x46ad13); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ad20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ad20); }
 let mut pc: u32 = 0x46ad20;
 loop { match pc {
 0x46ad20 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5f38u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ad30); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d754u32); cpu.push(0x46ad3e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ad50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ad50); }
 let mut pc: u32 = 0x46ad50;
 loop { match pc {
 0x46ad50 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5f48u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ad60); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e2ccu32); cpu.push(0x46ad78); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ad80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ad80); }
 let mut pc: u32 = 0x46ad80;
 loop { match pc {
 0x46ad80 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5f58u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ad90); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e2d8u32); cpu.push(0x46adb2); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046adc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46adc0); }
 let mut pc: u32 = 0x46adc0;
 loop { match pc {
 0x46adc0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5f68u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46add0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d8a8u32); cpu.push(0x46adde); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046adf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46adf0); }
 let mut pc: u32 = 0x46adf0;
 loop { match pc {
 0x46adf0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5f78u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ae00); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d8a0u32); cpu.push(0x46ae13); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ae20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ae20); }
 let mut pc: u32 = 0x46ae20;
 loop { match pc {
 0x46ae20 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5f88u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ae30); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d7acu32); cpu.push(0x46ae48); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ae50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ae50); }
 let mut pc: u32 = 0x46ae50;
 loop { match pc {
 0x46ae50 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5f9cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ae60); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72e34cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ae70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ae70); }
 let mut pc: u32 = 0x46ae70;
 loop { match pc {
 0x46ae70 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5fa8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ae80); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72d68cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ae90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ae90); }
 let mut pc: u32 = 0x46ae90;
 loop { match pc {
 0x46ae90 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5fb4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46aea0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e36cu32); cpu.push(0x46aeb3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046aec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46aec0); }
 let mut pc: u32 = 0x46aec0;
 loop { match pc {
 0x46aec0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5fbcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46aed0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e2d4u32); cpu.push(0x46aee3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046aef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46aef0); }
 let mut pc: u32 = 0x46aef0;
 loop { match pc {
 0x46aef0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5fc8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46af00); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e370u32); cpu.push(0x46af13); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046af20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46af20); }
 let mut pc: u32 = 0x46af20;
 loop { match pc {
 0x46af20 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5fd0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46af30); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e374u32); cpu.push(0x46af43); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046af50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46af50); }
 let mut pc: u32 = 0x46af50;
 loop { match pc {
 0x46af50 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5fdcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46af60); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d748u32); cpu.push(0x46af6e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046af80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46af80); }
 let mut pc: u32 = 0x46af80;
 loop { match pc {
 0x46af80 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5fecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46af90); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72dcccu32); cpu.push(0x46afd5); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(52);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046afe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46afe0); }
 let mut pc: u32 = 0x46afe0;
 loop { match pc {
 0x46afe0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f5ff8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46aff0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcdb884u32); cpu.push(0x46affe); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b010); }
 let mut pc: u32 = 0x46b010;
 loop { match pc {
 0x46b010 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6004u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b020); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dd34u32); cpu.push(0x46b033); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b040); }
 let mut pc: u32 = 0x46b040;
 loop { match pc {
 0x46b040 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6014u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b050); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d790u32); cpu.push(0x46b063); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b070); }
 let mut pc: u32 = 0x46b070;
 loop { match pc {
 0x46b070 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6024u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b080); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dd3cu32); cpu.push(0x46b093); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b0a0); }
 let mut pc: u32 = 0x46b0a0;
 loop { match pc {
 0x46b0a0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6034u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b0b0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e204u32); cpu.push(0x46b0c3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b0d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b0d0); }
 let mut pc: u32 = 0x46b0d0;
 loop { match pc {
 0x46b0d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6044u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b0e0); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0xcdbbdcu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b0f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b0f0); }
 let mut pc: u32 = 0x46b0f0;
 loop { match pc {
 0x46b0f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6050u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b100); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dcf8u32); cpu.push(0x46b113); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b120); }
 let mut pc: u32 = 0x46b120;
 loop { match pc {
 0x46b120 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6060u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b130); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e320u32); cpu.push(0x46b143); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b150); }
 let mut pc: u32 = 0x46b150;
 loop { match pc {
 0x46b150 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6070u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b160); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e21cu32); cpu.push(0x46b178); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b180); }
 let mut pc: u32 = 0x46b180;
 loop { match pc {
 0x46b180 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6080u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b190); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e224u32); cpu.push(0x46b1a8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b1b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b1b0); }
 let mut pc: u32 = 0x46b1b0;
 loop { match pc {
 0x46b1b0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6090u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b1c0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d668u32); cpu.push(0x46b1d8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b1e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b1e0); }
 let mut pc: u32 = 0x46b1e0;
 loop { match pc {
 0x46b1e0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f609cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b1f0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d6a8u32); cpu.push(0x46b208); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b210); }
 let mut pc: u32 = 0x46b210;
 loop { match pc {
 0x46b210 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f60a8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b220); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d6c0u32); cpu.push(0x46b238); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b240); }
 let mut pc: u32 = 0x46b240;
 loop { match pc {
 0x46b240 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f60b4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b250); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e2b4u32); cpu.push(0x46b268); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b270); }
 let mut pc: u32 = 0x46b270;
 loop { match pc {
 0x46b270 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f60c8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b280); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e2e4u32); cpu.push(0x46b298); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b2a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b2a0); }
 let mut pc: u32 = 0x46b2a0;
 loop { match pc {
 0x46b2a0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f60dcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b2b0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e378u32); cpu.push(0x46b2c3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b2d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b2d0); }
 let mut pc: u32 = 0x46b2d0;
 loop { match pc {
 0x46b2d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f60f0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b2e0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e1d0u32); cpu.push(0x46b2f3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b300); }
 let mut pc: u32 = 0x46b300;
 loop { match pc {
 0x46b300 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b310); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e190u32); cpu.push(0x46b323); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b330); }
 let mut pc: u32 = 0x46b330;
 loop { match pc {
 0x46b330 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6118u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b340); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e2c0u32); cpu.push(0x46b353); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b360); }
 let mut pc: u32 = 0x46b360;
 loop { match pc {
 0x46b360 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6128u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b370); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e2b0u32); cpu.push(0x46b37e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b390); }
 let mut pc: u32 = 0x46b390;
 loop { match pc {
 0x46b390 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6140u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b3a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcdbc70u32); cpu.push(0x46b3ae); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b3c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b3c0); }
 let mut pc: u32 = 0x46b3c0;
 loop { match pc {
 0x46b3c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6150u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b3d0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d784u32); cpu.push(0x46b3e8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b3f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b3f0); }
 let mut pc: u32 = 0x46b3f0;
 loop { match pc {
 0x46b3f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6160u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b400); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d788u32); cpu.push(0x46b418); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b420); }
 let mut pc: u32 = 0x46b420;
 loop { match pc {
 0x46b420 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6170u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b430); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e24cu32); cpu.push(0x46b448); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b450); }
 let mut pc: u32 = 0x46b450;
 loop { match pc {
 0x46b450 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6180u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b460); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e228u32); cpu.push(0x46b478); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b480); }
 let mut pc: u32 = 0x46b480;
 loop { match pc {
 0x46b480 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6190u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b490); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e22cu32); cpu.push(0x46b4a8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b4b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b4b0); }
 let mut pc: u32 = 0x46b4b0;
 loop { match pc {
 0x46b4b0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f61a0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b4c0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dd30u32); cpu.push(0x46b4e2); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b4f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b4f0); }
 let mut pc: u32 = 0x46b4f0;
 loop { match pc {
 0x46b4f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f61b0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b500); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d81cu32); cpu.push(0x46b51d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b520); }
 let mut pc: u32 = 0x46b520;
 loop { match pc {
 0x46b520 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f61ccu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b530); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d820u32); cpu.push(0x46b54d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b550); }
 let mut pc: u32 = 0x46b550;
 loop { match pc {
 0x46b550 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f61e8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b560); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d670u32); cpu.push(0x46b578); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b580); }
 let mut pc: u32 = 0x46b580;
 loop { match pc {
 0x46b580 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6200u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b590); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d680u32); cpu.push(0x46b5a8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b5b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b5b0); }
 let mut pc: u32 = 0x46b5b0;
 loop { match pc {
 0x46b5b0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4f6218u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b5cc); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x72d6b0u32); cpu.push(0x46b5d7); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b5e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b5e0); }
 let mut pc: u32 = 0x46b5e0;
 loop { match pc {
 0x46b5e0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6230u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b5f0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e244u32); cpu.push(0x46b5fe); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b610); }
 let mut pc: u32 = 0x46b610;
 loop { match pc {
 0x46b610 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6240u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b620); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d7a8u32); cpu.push(0x46b638); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b640); }
 let mut pc: u32 = 0x46b640;
 loop { match pc {
 0x46b640 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6250u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b650); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e20cu32); cpu.push(0x46b663); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b670); }
 let mut pc: u32 = 0x46b670;
 loop { match pc {
 0x46b670 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f625cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b680); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e2bcu32); cpu.push(0x46b68e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b6a0); }
 let mut pc: u32 = 0x46b6a0;
 loop { match pc {
 0x46b6a0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6268u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b6b0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e210u32); cpu.push(0x46b6be); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b6d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b6d0); }
 let mut pc: u32 = 0x46b6d0;
 loop { match pc {
 0x46b6d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6274u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b6e0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d704u32); cpu.push(0x46b6ee); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b700); }
 let mut pc: u32 = 0x46b700;
 loop { match pc {
 0x46b700 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6280u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b710); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e1fcu32); cpu.push(0x46b71e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b730); }
 let mut pc: u32 = 0x46b730;
 loop { match pc {
 0x46b730 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f628cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b740); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d6f4u32); cpu.push(0x46b74e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b760); }
 let mut pc: u32 = 0x46b760;
 loop { match pc {
 0x46b760 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6298u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b770); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e248u32); cpu.push(0x46b77e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b790); }
 let mut pc: u32 = 0x46b790;
 loop { match pc {
 0x46b790 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f62a4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b7a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d6d8u32); cpu.push(0x46b7ae); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b7c0); }
 let mut pc: u32 = 0x46b7c0;
 loop { match pc {
 0x46b7c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f62b0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b7d0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d6d4u32); cpu.push(0x46b7de); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b7f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b7f0); }
 let mut pc: u32 = 0x46b7f0;
 loop { match pc {
 0x46b7f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f62bcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b800); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e27cu32); cpu.push(0x46b80e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b820); }
 let mut pc: u32 = 0x46b820;
 loop { match pc {
 0x46b820 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f62c8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b830); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72e1c0u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b840); }
 let mut pc: u32 = 0x46b840;
 loop { match pc {
 0x46b840 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f62d8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b850); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72dd38u32); cpu.push(0x46b868); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b870); }
 let mut pc: u32 = 0x46b870;
 loop { match pc {
 0x46b870 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f62f0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b880); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcdb864u32); cpu.push(0x46b88e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b8a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b8a0); }
 let mut pc: u32 = 0x46b8a0;
 loop { match pc {
 0x46b8a0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6300u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b8b0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcdba2cu32); cpu.push(0x46b8be); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b8d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b8d0); }
 let mut pc: u32 = 0x46b8d0;
 loop { match pc {
 0x46b8d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f630cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b8e0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcdba88u32); cpu.push(0x46b8ee); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b900); }
 let mut pc: u32 = 0x46b900;
 loop { match pc {
 0x46b900 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f631cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b910); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e340u32); cpu.push(0x46b923); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b930); }
 let mut pc: u32 = 0x46b930;
 loop { match pc {
 0x46b930 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f632cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b940); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e2e8u32); cpu.push(0x46b953); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b960); }
 let mut pc: u32 = 0x46b960;
 loop { match pc {
 0x46b960 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f633cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b970); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e348u32); cpu.push(0x46b983); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b990); }
 let mut pc: u32 = 0x46b990;
 loop { match pc {
 0x46b990 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f634cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b9a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e2a8u32); cpu.push(0x46b9b3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b9c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b9c0); }
 let mut pc: u32 = 0x46b9c0;
 loop { match pc {
 0x46b9c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f635cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46b9d0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e268u32); cpu.push(0x46b9e8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046b9f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46b9f0); }
 let mut pc: u32 = 0x46b9f0;
 loop { match pc {
 0x46b9f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6368u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ba00); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d8bcu32); cpu.push(0x46ba18); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ba20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ba20); }
 let mut pc: u32 = 0x46ba20;
 loop { match pc {
 0x46ba20 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6374u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ba30); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e258u32); cpu.push(0x46ba48); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ba50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ba50); }
 let mut pc: u32 = 0x46ba50;
 loop { match pc {
 0x46ba50 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6380u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ba60); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d8c8u32); cpu.push(0x46ba78); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ba80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ba80); }
 let mut pc: u32 = 0x46ba80;
 loop { match pc {
 0x46ba80 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f638cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ba90); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dd24u32); cpu.push(0x46baa3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bab0); }
 let mut pc: u32 = 0x46bab0;
 loop { match pc {
 0x46bab0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f639cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bac0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d75cu32); cpu.push(0x46bace); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bae0); }
 let mut pc: u32 = 0x46bae0;
 loop { match pc {
 0x46bae0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f63acu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46baf0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d740u32); cpu.push(0x46bafe); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bb10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bb10); }
 let mut pc: u32 = 0x46bb10;
 loop { match pc {
 0x46bb10 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f63b8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bb20); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72e1b8u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bb30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bb30); }
 let mut pc: u32 = 0x46bb30;
 loop { match pc {
 0x46bb30 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f63c8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bb40); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d8b0u32); cpu.push(0x46bb4e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bb60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bb60); }
 let mut pc: u32 = 0x46bb60;
 loop { match pc {
 0x46bb60 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f63d8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bb70); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d8a4u32); cpu.push(0x46bb7e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bb90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bb90); }
 let mut pc: u32 = 0x46bb90;
 loop { match pc {
 0x46bb90 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f63e8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bba0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d718u32); cpu.push(0x46bbae); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bbc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bbc0); }
 let mut pc: u32 = 0x46bbc0;
 loop { match pc {
 0x46bbc0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f63f4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bbd0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e158u32); cpu.push(0x46bbde); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bbf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bbf0); }
 let mut pc: u32 = 0x46bbf0;
 loop { match pc {
 0x46bbf0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6400u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bc00); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e294u32); cpu.push(0x46bc31); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(36);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bc40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bc40); }
 let mut pc: u32 = 0x46bc40;
 loop { match pc {
 0x46bc40 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f640cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bc50); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e298u32); cpu.push(0x46bc77); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bc80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bc80); }
 let mut pc: u32 = 0x46bc80;
 loop { match pc {
 0x46bc80 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6418u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bc90); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e2a0u32); cpu.push(0x46bcdf); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(60);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bcf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bcf0); }
 let mut pc: u32 = 0x46bcf0;
 loop { match pc {
 0x46bcf0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6424u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bd00); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e2a4u32); cpu.push(0x46bd3b); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(44);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bd40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bd40); }
 let mut pc: u32 = 0x46bd40;
 loop { match pc {
 0x46bd40 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6430u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bd50); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d8b4u32); cpu.push(0x46bd72); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bd80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bd80); }
 let mut pc: u32 = 0x46bd80;
 loop { match pc {
 0x46bd80 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6440u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bd90); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d8acu32); cpu.push(0x46bda8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bdb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bdb0); }
 let mut pc: u32 = 0x46bdb0;
 loop { match pc {
 0x46bdb0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6450u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bdc0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d89cu32); cpu.push(0x46bdfb); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(44);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046be00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46be00); }
 let mut pc: u32 = 0x46be00;
 loop { match pc {
 0x46be00 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6460u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46be10); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d894u32); cpu.push(0x46be37); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046be40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46be40); }
 let mut pc: u32 = 0x46be40;
 loop { match pc {
 0x46be40 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6470u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46be50); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d888u32); cpu.push(0x46be68); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046be70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46be70); }
 let mut pc: u32 = 0x46be70;
 loop { match pc {
 0x46be70 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6480u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46be80); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d774u32); cpu.push(0x46be98); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bea0); }
 let mut pc: u32 = 0x46bea0;
 loop { match pc {
 0x46bea0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6490u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46beb0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d884u32); cpu.push(0x46bec8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bed0); }
 let mut pc: u32 = 0x46bed0;
 loop { match pc {
 0x46bed0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f64a0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bee0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d76cu32); cpu.push(0x46bef8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bf00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bf00); }
 let mut pc: u32 = 0x46bf00;
 loop { match pc {
 0x46bf00 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f64b0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bf10); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72dcfcu32); cpu.push(0x46bf1e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bf30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bf30); }
 let mut pc: u32 = 0x46bf30;
 loop { match pc {
 0x46bf30 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f64c0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bf40); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e19cu32); cpu.push(0x46bf4e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bf60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bf60); }
 let mut pc: u32 = 0x46bf60;
 loop { match pc {
 0x46bf60 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f64d0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bf70); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e1a8u32); cpu.push(0x46bf7e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bf90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bf90); }
 let mut pc: u32 = 0x46bf90;
 loop { match pc {
 0x46bf90 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f64e0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bfa0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d744u32); cpu.push(0x46bfb3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bfc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bfc0); }
 let mut pc: u32 = 0x46bfc0;
 loop { match pc {
 0x46bfc0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f64ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46bfd0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e16cu32); cpu.push(0x46bfe8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046bff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46bff0); }
 let mut pc: u32 = 0x46bff0;
 loop { match pc {
 0x46bff0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f64f8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c000); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72dd10u32); cpu.push(0x46c00e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c020); }
 let mut pc: u32 = 0x46c020;
 loop { match pc {
 0x46c020 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6508u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c030); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e160u32); cpu.push(0x46c057); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c060); }
 let mut pc: u32 = 0x46c060;
 loop { match pc {
 0x46c060 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6514u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c070); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72dd18u32); cpu.push(0x46c07e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c090); }
 let mut pc: u32 = 0x46c090;
 loop { match pc {
 0x46c090 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6524u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c0a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e168u32); cpu.push(0x46c0b8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c0c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c0c0); }
 let mut pc: u32 = 0x46c0c0;
 loop { match pc {
 0x46c0c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6530u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c0d0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72dd0cu32); cpu.push(0x46c0de); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c0f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c0f0); }
 let mut pc: u32 = 0x46c0f0;
 loop { match pc {
 0x46c0f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6540u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c100); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e178u32); cpu.push(0x46c118); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c120); }
 let mut pc: u32 = 0x46c120;
 loop { match pc {
 0x46c120 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f654cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c130); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72dd04u32); cpu.push(0x46c13e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c150); }
 let mut pc: u32 = 0x46c150;
 loop { match pc {
 0x46c150 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f655cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c160); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e150u32); cpu.push(0x46c178); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c180); }
 let mut pc: u32 = 0x46c180;
 loop { match pc {
 0x46c180 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6568u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c190); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72dcecu32); cpu.push(0x46c19e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c1b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c1b0); }
 let mut pc: u32 = 0x46c1b0;
 loop { match pc {
 0x46c1b0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6578u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c1c0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d8c0u32); cpu.push(0x46c1d8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c1e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c1e0); }
 let mut pc: u32 = 0x46c1e0;
 loop { match pc {
 0x46c1e0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f658cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c1f0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e230u32); cpu.push(0x46c235); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(52);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c240); }
 let mut pc: u32 = 0x46c240;
 loop { match pc {
 0x46c240 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6598u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c250); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d6dcu32); cpu.push(0x46c25e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c270); }
 let mut pc: u32 = 0x46c270;
 loop { match pc {
 0x46c270 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f65a8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c280); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d794u32); cpu.push(0x46c298); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c2a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c2a0); }
 let mut pc: u32 = 0x46c2a0;
 loop { match pc {
 0x46c2a0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f65b8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c2b0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e380u32); cpu.push(0x46c2c8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c2d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c2d0); }
 let mut pc: u32 = 0x46c2d0;
 loop { match pc {
 0x46c2d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f65c8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c2e0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e314u32); cpu.push(0x46c2f8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c300); }
 let mut pc: u32 = 0x46c300;
 loop { match pc {
 0x46c300 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f65d8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c310); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e14cu32); cpu.push(0x46c323); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c330); }
 let mut pc: u32 = 0x46c330;
 loop { match pc {
 0x46c330 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f65e8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c340); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e154u32); cpu.push(0x46c353); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c360); }
 let mut pc: u32 = 0x46c360;
 loop { match pc {
 0x46c360 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f65f8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c370); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dcdcu32); cpu.push(0x46c383); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c390); }
 let mut pc: u32 = 0x46c390;
 loop { match pc {
 0x46c390 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f660cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c3a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dcd4u32); cpu.push(0x46c3b3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c3c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c3c0); }
 let mut pc: u32 = 0x46c3c0;
 loop { match pc {
 0x46c3c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6620u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c3d0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e2b8u32); cpu.push(0x46c3e3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c3f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c3f0); }
 let mut pc: u32 = 0x46c3f0;
 loop { match pc {
 0x46c3f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6630u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c400); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d78cu32); cpu.push(0x46c40e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c420); }
 let mut pc: u32 = 0x46c420;
 loop { match pc {
 0x46c420 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x4f6640u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c43c); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x72d830u32); cpu.push(0x46c447); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c450); }
 let mut pc: u32 = 0x46c450;
 loop { match pc {
 0x46c450 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6660u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c460); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e144u32); cpu.push(0x46c473); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c480); }
 let mut pc: u32 = 0x46c480;
 loop { match pc {
 0x46c480 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6674u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c490); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d71cu32); cpu.push(0x46c49e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c4b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c4b0); }
 let mut pc: u32 = 0x46c4b0;
 loop { match pc {
 0x46c4b0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6688u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c4c0); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72d840u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c4d0); }
 let mut pc: u32 = 0x46c4d0;
 loop { match pc {
 0x46c4d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6698u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c4e0); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72d6b8u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c4f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c4f0); }
 let mut pc: u32 = 0x46c4f0;
 loop { match pc {
 0x46c4f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f66acu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c500); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72d82cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c510); }
 let mut pc: u32 = 0x46c510;
 loop { match pc {
 0x46c510 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f66bcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c520); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72e164u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c530); }
 let mut pc: u32 = 0x46c530;
 loop { match pc {
 0x46c530 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f66c8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c540); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72dd08u32); cpu.push(0x46c558); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c560); }
 let mut pc: u32 = 0x46c560;
 loop { match pc {
 0x46c560 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f66e0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c570); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d780u32); cpu.push(0x46c57e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c590); }
 let mut pc: u32 = 0x46c590;
 loop { match pc {
 0x46c590 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f66f0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c5a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d8c4u32); cpu.push(0x46c5ae); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c5c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c5c0); }
 let mut pc: u32 = 0x46c5c0;
 loop { match pc {
 0x46c5c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6704u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c5d0); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = cpu.r32(0x72d728u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c5e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c5e0); }
 let mut pc: u32 = 0x46c5e0;
 loop { match pc {
 0x46c5e0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6714u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c5f0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d80cu32); cpu.push(0x46c5fe); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c610); }
 let mut pc: u32 = 0x46c610;
 loop { match pc {
 0x46c610 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6720u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c620); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72dcd0u32); cpu.push(0x46c63d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c640); }
 let mut pc: u32 = 0x46c640;
 loop { match pc {
 0x46c640 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6730u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c650); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d7d4u32); cpu.push(0x46c65e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c670); }
 let mut pc: u32 = 0x46c670;
 loop { match pc {
 0x46c670 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6740u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c680); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dce4u32); cpu.push(0x46c693); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c6a0); }
 let mut pc: u32 = 0x46c6a0;
 loop { match pc {
 0x46c6a0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6730u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c6b0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d7f4u32); cpu.push(0x46c6be); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c6d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c6d0); }
 let mut pc: u32 = 0x46c6d0;
 loop { match pc {
 0x46c6d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6750u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c6e0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dcf4u32); cpu.push(0x46c6f3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c700); }
 let mut pc: u32 = 0x46c700;
 loop { match pc {
 0x46c700 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6760u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c710); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d800u32); cpu.push(0x46c71e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c730); }
 let mut pc: u32 = 0x46c730;
 loop { match pc {
 0x46c730 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6770u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c740); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e1d4u32); cpu.push(0x46c753); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c760); }
 let mut pc: u32 = 0x46c760;
 loop { match pc {
 0x46c760 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6780u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c770); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d848u32); cpu.push(0x46c77e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c790); }
 let mut pc: u32 = 0x46c790;
 loop { match pc {
 0x46c790 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6790u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c7a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72dce0u32); cpu.push(0x46c7c7); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c7d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c7d0); }
 let mut pc: u32 = 0x46c7d0;
 loop { match pc {
 0x46c7d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f67a0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c7e0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d804u32); cpu.push(0x46c7ee); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c800); }
 let mut pc: u32 = 0x46c800;
 loop { match pc {
 0x46c800 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f67b0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c810); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72dcf0u32); cpu.push(0x46c828); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c830); }
 let mut pc: u32 = 0x46c830;
 loop { match pc {
 0x46c830 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f67c0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c840); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d818u32); cpu.push(0x46c84e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c860); }
 let mut pc: u32 = 0x46c860;
 loop { match pc {
 0x46c860 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f67d0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c870); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e1ccu32); cpu.push(0x46c888); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c890); }
 let mut pc: u32 = 0x46c890;
 loop { match pc {
 0x46c890 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f67e0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c8a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d824u32); cpu.push(0x46c8ae); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c8c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c8c0); }
 let mut pc: u32 = 0x46c8c0;
 loop { match pc {
 0x46c8c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f67f0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c8d0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72e1e8u32); cpu.push(0x46c8e8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c8f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c8f0); }
 let mut pc: u32 = 0x46c8f0;
 loop { match pc {
 0x46c8f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6800u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c900); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d84cu32); cpu.push(0x46c90e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c920); }
 let mut pc: u32 = 0x46c920;
 loop { match pc {
 0x46c920 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6810u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c930); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72dce8u32); cpu.push(0x46c961); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(36);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c970); }
 let mut pc: u32 = 0x46c970;
 loop { match pc {
 0x46c970 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6820u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c980); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d828u32); cpu.push(0x46c98e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c9a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c9a0); }
 let mut pc: u32 = 0x46c9a0;
 loop { match pc {
 0x46c9a0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6830u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c9b0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e1c4u32); cpu.push(0x46c9cd); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046c9d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46c9d0); }
 let mut pc: u32 = 0x46c9d0;
 loop { match pc {
 0x46c9d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6840u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46c9e0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d838u32); cpu.push(0x46c9ee); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ca00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ca00); }
 let mut pc: u32 = 0x46ca00;
 loop { match pc {
 0x46ca00 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6850u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ca10); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e1e0u32); cpu.push(0x46ca2d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ca30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ca30); }
 let mut pc: u32 = 0x46ca30;
 loop { match pc {
 0x46ca30 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6860u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ca40); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d83cu32); cpu.push(0x46ca4e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ca60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ca60); }
 let mut pc: u32 = 0x46ca60;
 loop { match pc {
 0x46ca60 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6870u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ca70); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e1f8u32); cpu.push(0x46ca8d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ca90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ca90); }
 let mut pc: u32 = 0x46ca90;
 loop { match pc {
 0x46ca90 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6880u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46caa0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d86cu32); cpu.push(0x46caae); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cac0); }
 let mut pc: u32 = 0x46cac0;
 loop { match pc {
 0x46cac0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6890u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cad0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72dd14u32); cpu.push(0x46cade); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046caf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46caf0); }
 let mut pc: u32 = 0x46caf0;
 loop { match pc {
 0x46caf0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f68a0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cb00); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e18cu32); cpu.push(0x46cb2c); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(32);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cb30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cb30); }
 let mut pc: u32 = 0x46cb30;
 loop { match pc {
 0x46cb30 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f68b0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cb40); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d87cu32); cpu.push(0x46cb71); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(36);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cb80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cb80); }
 let mut pc: u32 = 0x46cb80;
 loop { match pc {
 0x46cb80 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f68bcu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cb90); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d6c8u32); cpu.push(0x46cba3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cbb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cbb0); }
 let mut pc: u32 = 0x46cbb0;
 loop { match pc {
 0x46cbb0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f68c8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cbc0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d85cu32); cpu.push(0x46cbdd); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cbe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cbe0); }
 let mut pc: u32 = 0x46cbe0;
 loop { match pc {
 0x46cbe0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f68d4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cbf0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d714u32); cpu.push(0x46cc03); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cc10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cc10); }
 let mut pc: u32 = 0x46cc10;
 loop { match pc {
 0x46cc10 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f68e0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cc20); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d864u32); cpu.push(0x46cc3d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cc40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cc40); }
 let mut pc: u32 = 0x46cc40;
 loop { match pc {
 0x46cc40 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f68ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cc50); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d700u32); cpu.push(0x46cc63); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cc70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cc70); }
 let mut pc: u32 = 0x46cc70;
 loop { match pc {
 0x46cc70 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f68f8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cc80); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d890u32); cpu.push(0x46cc9d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cca0); }
 let mut pc: u32 = 0x46cca0;
 loop { match pc {
 0x46cca0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6904u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ccb0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d810u32); cpu.push(0x46ccc3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ccd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ccd0); }
 let mut pc: u32 = 0x46ccd0;
 loop { match pc {
 0x46ccd0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6910u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cce0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcdb7f0u32); cpu.push(0x46ccee); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cd00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cd00); }
 let mut pc: u32 = 0x46cd00;
 loop { match pc {
 0x46cd00 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6920u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cd10); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e26cu32); cpu.push(0x46cd41); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(36);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cd50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cd50); }
 let mut pc: u32 = 0x46cd50;
 loop { match pc {
 0x46cd50 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f692cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cd60); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72e264u32); cpu.push(0x46cd7d); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cd80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cd80); }
 let mut pc: u32 = 0x46cd80;
 loop { match pc {
 0x46cd80 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6938u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cd90); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d7b0u32); cpu.push(0x46cdb7); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cdc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cdc0); }
 let mut pc: u32 = 0x46cdc0;
 loop { match pc {
 0x46cdc0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6944u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cdd0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d7a4u32); cpu.push(0x46cde8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cdf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cdf0); }
 let mut pc: u32 = 0x46cdf0;
 loop { match pc {
 0x46cdf0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x4f6950u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ce18); f_004c2b00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x72dcd8u32); cpu.push(0x46ce25); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ce30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ce30); }
 let mut pc: u32 = 0x46ce30;
 loop { match pc {
 0x46ce30 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6970u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ce40); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72e15cu32); cpu.push(0x46ce53); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ce60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ce60); }
 let mut pc: u32 = 0x46ce60;
 loop { match pc {
 0x46ce60 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6980u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ce70); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d808u32); cpu.push(0x46ce7e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046ce90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46ce90); }
 let mut pc: u32 = 0x46ce90;
 loop { match pc {
 0x46ce90 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6990u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cea0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72dd28u32); cpu.push(0x46ceb8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cec0); }
 let mut pc: u32 = 0x46cec0;
 loop { match pc {
 0x46cec0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f69a0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46ced0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d814u32); cpu.push(0x46cede); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cef0); }
 let mut pc: u32 = 0x46cef0;
 loop { match pc {
 0x46cef0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f69b0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cf00); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d664u32); cpu.push(0x46cf18); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cf20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cf20); }
 let mut pc: u32 = 0x46cf20;
 loop { match pc {
 0x46cf20 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f69c0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cf30); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d7fcu32); cpu.push(0x46cf43); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cf50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cf50); }
 let mut pc: u32 = 0x46cf50;
 loop { match pc {
 0x46cf50 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f69d0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cf60); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d698u32); cpu.push(0x46cf6e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cf80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cf80); }
 let mut pc: u32 = 0x46cf80;
 loop { match pc {
 0x46cf80 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f69e0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cf90); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d7f8u32); cpu.push(0x46cf9e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cfb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cfb0); }
 let mut pc: u32 = 0x46cfb0;
 loop { match pc {
 0x46cfb0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f69f0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cfc0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d6acu32); cpu.push(0x46cfce); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046cfe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46cfe0); }
 let mut pc: u32 = 0x46cfe0;
 loop { match pc {
 0x46cfe0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6a00u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46cff0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d7e8u32); cpu.push(0x46cffe); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d010); }
 let mut pc: u32 = 0x46d010;
 loop { match pc {
 0x46d010 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6a10u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d020); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d6c4u32); cpu.push(0x46d02e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d040); }
 let mut pc: u32 = 0x46d040;
 loop { match pc {
 0x46d040 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6a20u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d050); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d7c0u32); cpu.push(0x46d05e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d070); }
 let mut pc: u32 = 0x46d070;
 loop { match pc {
 0x46d070 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6a30u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d080); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d6fcu32); cpu.push(0x46d08e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d0a0); }
 let mut pc: u32 = 0x46d0a0;
 loop { match pc {
 0x46d0a0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6a40u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d0b0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d7ecu32); cpu.push(0x46d0cd); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d0d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d0d0); }
 let mut pc: u32 = 0x46d0d0;
 loop { match pc {
 0x46d0d0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6a50u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d0e0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d6bcu32); cpu.push(0x46d0ee); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d100); }
 let mut pc: u32 = 0x46d100;
 loop { match pc {
 0x46d100 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6a60u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d110); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d7e4u32); cpu.push(0x46d123); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d130); }
 let mut pc: u32 = 0x46d130;
 loop { match pc {
 0x46d130 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6a70u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d140); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d660u32); cpu.push(0x46d14e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d160); }
 let mut pc: u32 = 0x46d160;
 loop { match pc {
 0x46d160 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6a80u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d170); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d7dcu32); cpu.push(0x46d183); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d190); }
 let mut pc: u32 = 0x46d190;
 loop { match pc {
 0x46d190 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6a90u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d1a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d674u32); cpu.push(0x46d1ae); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d1c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d1c0); }
 let mut pc: u32 = 0x46d1c0;
 loop { match pc {
 0x46d1c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6aa0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d1d0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x72d7b8u32); cpu.push(0x46d1e3); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d1f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d1f0); }
 let mut pc: u32 = 0x46d1f0;
 loop { match pc {
 0x46d1f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6ab0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d200); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d710u32); cpu.push(0x46d20e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d220); }
 let mut pc: u32 = 0x46d220;
 loop { match pc {
 0x46d220 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6ac0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d230); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d7e0u32); cpu.push(0x46d257); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d260); }
 let mut pc: u32 = 0x46d260;
 loop { match pc {
 0x46d260 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6ad0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d270); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d66cu32); cpu.push(0x46d27e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d290); }
 let mut pc: u32 = 0x46d290;
 loop { match pc {
 0x46d290 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6ae0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d2a0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d7d8u32); cpu.push(0x46d2b8); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d2c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d2c0); }
 let mut pc: u32 = 0x46d2c0;
 loop { match pc {
 0x46d2c0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6af0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d2d0); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d678u32); cpu.push(0x46d2de); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d2f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d2f0); }
 let mut pc: u32 = 0x46d2f0;
 loop { match pc {
 0x46d2f0 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6b00u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d300); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d7c8u32); cpu.push(0x46d318); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d320); }
 let mut pc: u32 = 0x46d320;
 loop { match pc {
 0x46d320 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6b10u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d330); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x72d688u32); cpu.push(0x46d33e); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046d350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46d350); }
 let mut pc: u32 = 0x46d350;
 loop { match pc {
 0x46d350 => {
  { let v: u32 = cpu.r32(0xcdad68u32); cpu.eax = v; }
  { let v = 0x4f6b20u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x46d360); f_004c2b00(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x72d7b4u32); cpu.push(0x46d378); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
