#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_110734e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110734e0); }
 let mut pc: u32 = 0x110734e0;
 loop { match pc {
 0x110734e0 => {
  { let v = 0x11175524u32; cpu.push(v); }
  { let v = 0x1117550cu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116fa20u32; cpu.push(v); }
  { let v: u32 = 0x11194838u32; cpu.ecx = v; }
  cpu.push(0x11073500); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073520); }
 let mut pc: u32 = 0x11073520;
 loop { match pc {
 0x11073520 => {
  { let v: u32 = 0x11194838u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073530); }
 let mut pc: u32 = 0x11073530;
 loop { match pc {
 0x11073530 => {
  cpu.push(0x11073535); f_11073540(cpu);
  pc = 0x11073570; continue;
 }
 0x11073570 => {
  { let v = 0x11073580u32; cpu.push(v); }
  cpu.push(0x1107357a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073540); }
 let mut pc: u32 = 0x11073540;
 loop { match pc {
 0x11073540 => {
  { let v = 0x11175564u32; cpu.push(v); }
  { let v = 0x111754d0u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175558u32; cpu.push(v); }
  { let v: u32 = 0x11193980u32; cpu.ecx = v; }
  cpu.push(0x11073560); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073580); }
 let mut pc: u32 = 0x11073580;
 loop { match pc {
 0x11073580 => {
  { let v: u32 = 0x11193980u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073590); }
 let mut pc: u32 = 0x11073590;
 loop { match pc {
 0x11073590 => {
  cpu.push(0x11073595); f_110735a0(cpu);
  pc = 0x110735d0; continue;
 }
 0x110735d0 => {
  { let v = 0x110735e0u32; cpu.push(v); }
  cpu.push(0x110735da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110735a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110735a0); }
 let mut pc: u32 = 0x110735a0;
 loop { match pc {
 0x110735a0 => {
  { let v = 0x111755c0u32; cpu.push(v); }
  { let v = 0x111755b4u32; cpu.push(v); }
  { let v = 0x1117559cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175594u32; cpu.push(v); }
  { let v: u32 = 0x11194ba8u32; cpu.ecx = v; }
  cpu.push(0x110735c0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110735e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110735e0); }
 let mut pc: u32 = 0x110735e0;
 loop { match pc {
 0x110735e0 => {
  { let v: u32 = 0x11194ba8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110735f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110735f0); }
 let mut pc: u32 = 0x110735f0;
 loop { match pc {
 0x110735f0 => {
  cpu.push(0x110735f5); f_11073600(cpu);
  pc = 0x11073630; continue;
 }
 0x11073630 => {
  { let v = 0x11073640u32; cpu.push(v); }
  cpu.push(0x1107363a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073600); }
 let mut pc: u32 = 0x11073600;
 loop { match pc {
 0x11073600 => {
  { let v = 0x111755f8u32; cpu.push(v); }
  { let v = 0x111755ecu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117170cu32; cpu.push(v); }
  { let v: u32 = 0x111952b8u32; cpu.ecx = v; }
  cpu.push(0x11073620); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073640); }
 let mut pc: u32 = 0x11073640;
 loop { match pc {
 0x11073640 => {
  { let v: u32 = 0x111952b8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073650); }
 let mut pc: u32 = 0x11073650;
 loop { match pc {
 0x11073650 => {
  cpu.push(0x11073655); f_11073660(cpu);
  pc = 0x11073690; continue;
 }
 0x11073690 => {
  { let v = 0x110736a0u32; cpu.push(v); }
  cpu.push(0x1107369a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073660); }
 let mut pc: u32 = 0x11073660;
 loop { match pc {
 0x11073660 => {
  { let v = 0x111756f0u32; cpu.push(v); }
  { let v = 0x1117569cu32; cpu.push(v); }
  { let v = 0x11175690u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x11175688u32; cpu.push(v); }
  { let v: u32 = 0x11194ec8u32; cpu.ecx = v; }
  cpu.push(0x11073680); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110736a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110736a0); }
 let mut pc: u32 = 0x110736a0;
 loop { match pc {
 0x110736a0 => {
  { let v: u32 = 0x11194ec8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110736b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110736b0); }
 let mut pc: u32 = 0x110736b0;
 loop { match pc {
 0x110736b0 => {
  cpu.push(0x110736b5); f_110736c0(cpu);
  pc = 0x110736f0; continue;
 }
 0x110736f0 => {
  { let v = 0x11073700u32; cpu.push(v); }
  cpu.push(0x110736fa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110736c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110736c0); }
 let mut pc: u32 = 0x110736c0;
 loop { match pc {
 0x110736c0 => {
  { let v = 0x1117581cu32; cpu.push(v); }
  { let v = 0x1117569cu32; cpu.push(v); }
  { let v = 0x11175690u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x11175810u32; cpu.push(v); }
  { let v: u32 = 0x111950f8u32; cpu.ecx = v; }
  cpu.push(0x110736e0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073700); }
 let mut pc: u32 = 0x11073700;
 loop { match pc {
 0x11073700 => {
  { let v: u32 = 0x111950f8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073710); }
 let mut pc: u32 = 0x11073710;
 loop { match pc {
 0x11073710 => {
  cpu.push(0x11073715); f_11073720(cpu);
  pc = 0x11073750; continue;
 }
 0x11073750 => {
  { let v = 0x11073760u32; cpu.push(v); }
  cpu.push(0x1107375a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073720); }
 let mut pc: u32 = 0x11073720;
 loop { match pc {
 0x11073720 => {
  { let v = 0x1117596cu32; cpu.push(v); }
  { let v = 0x1117595cu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x11175954u32; cpu.push(v); }
  { let v: u32 = 0x11194658u32; cpu.ecx = v; }
  cpu.push(0x11073740); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073760); }
 let mut pc: u32 = 0x11073760;
 loop { match pc {
 0x11073760 => {
  { let v: u32 = 0x11194658u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073770); }
 let mut pc: u32 = 0x11073770;
 loop { match pc {
 0x11073770 => {
  cpu.push(0x11073775); f_11073780(cpu);
  pc = 0x110737b0; continue;
 }
 0x110737b0 => {
  { let v = 0x110737c0u32; cpu.push(v); }
  cpu.push(0x110737ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073780); }
 let mut pc: u32 = 0x11073780;
 loop { match pc {
 0x11073780 => {
  { let v = 0x111759a0u32; cpu.push(v); }
  { let v = 0x11175994u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117598cu32; cpu.push(v); }
  { let v: u32 = 0x111948d8u32; cpu.ecx = v; }
  cpu.push(0x110737a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110737c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110737c0); }
 let mut pc: u32 = 0x110737c0;
 loop { match pc {
 0x110737c0 => {
  { let v: u32 = 0x111948d8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110737d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110737d0); }
 let mut pc: u32 = 0x110737d0;
 loop { match pc {
 0x110737d0 => {
  cpu.push(0x110737d5); f_110737e0(cpu);
  pc = 0x11073810; continue;
 }
 0x11073810 => {
  { let v = 0x11073820u32; cpu.push(v); }
  cpu.push(0x1107381a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110737e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110737e0); }
 let mut pc: u32 = 0x110737e0;
 loop { match pc {
 0x110737e0 => {
  { let v = 0x111759f4u32; cpu.push(v); }
  { let v = 0x111759d0u32; cpu.push(v); }
  { let v = 0x111759ccu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111759c0u32; cpu.push(v); }
  { let v: u32 = 0x11194428u32; cpu.ecx = v; }
  cpu.push(0x11073800); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073820); }
 let mut pc: u32 = 0x11073820;
 loop { match pc {
 0x11073820 => {
  { let v: u32 = 0x11194428u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073830); }
 let mut pc: u32 = 0x11073830;
 loop { match pc {
 0x11073830 => {
  cpu.push(0x11073835); f_11073840(cpu);
  pc = 0x11073860; continue;
 }
 0x11073860 => {
  { let v = 0x11073870u32; cpu.push(v); }
  cpu.push(0x1107386a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073840); }
 let mut pc: u32 = 0x11073840;
 loop { match pc {
 0x11073840 => {
  { let v = 0x11175a6cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175a5cu32; cpu.push(v); }
  { let v: u32 = 0x11194ce8u32; cpu.ecx = v; }
  cpu.push(0x1107385a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073870); }
 let mut pc: u32 = 0x11073870;
 loop { match pc {
 0x11073870 => {
  { let v: u32 = 0x11194ce8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073880); }
 let mut pc: u32 = 0x11073880;
 loop { match pc {
 0x11073880 => {
  cpu.push(0x11073885); f_11073890(cpu);
  pc = 0x110738c0; continue;
 }
 0x110738c0 => {
  { let v = 0x110738d0u32; cpu.push(v); }
  cpu.push(0x110738ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073890); }
 let mut pc: u32 = 0x11073890;
 loop { match pc {
 0x11073890 => {
  { let v = 0x11175aecu32; cpu.push(v); }
  { let v = 0x11175a9cu32; cpu.push(v); }
  { let v = 0x1116c950u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175a94u32; cpu.push(v); }
  { let v: u32 = 0x11194978u32; cpu.ecx = v; }
  cpu.push(0x110738b0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110738d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110738d0); }
 let mut pc: u32 = 0x110738d0;
 loop { match pc {
 0x110738d0 => {
  { let v: u32 = 0x11194978u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110738e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110738e0); }
 let mut pc: u32 = 0x110738e0;
 loop { match pc {
 0x110738e0 => {
  cpu.push(0x110738e5); f_110738f0(cpu);
  pc = 0x11073920; continue;
 }
 0x11073920 => {
  { let v = 0x11073930u32; cpu.push(v); }
  cpu.push(0x1107392a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110738f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110738f0); }
 let mut pc: u32 = 0x110738f0;
 loop { match pc {
 0x110738f0 => {
  { let v = 0x11175be0u32; cpu.push(v); }
  { let v = 0x11175bd4u32; cpu.push(v); }
  { let v = 0x1116b6e4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175bc8u32; cpu.push(v); }
  { let v: u32 = 0x11194928u32; cpu.ecx = v; }
  cpu.push(0x11073910); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073930); }
 let mut pc: u32 = 0x11073930;
 loop { match pc {
 0x11073930 => {
  { let v: u32 = 0x11194928u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073940); }
 let mut pc: u32 = 0x11073940;
 loop { match pc {
 0x11073940 => {
  cpu.push(0x11073945); f_11073950(cpu);
  pc = 0x11073980; continue;
 }
 0x11073980 => {
  { let v = 0x11073990u32; cpu.push(v); }
  cpu.push(0x1107398a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073950); }
 let mut pc: u32 = 0x11073950;
 loop { match pc {
 0x11073950 => {
  { let v = 0x11175c68u32; cpu.push(v); }
  { let v = 0x11175c4cu32; cpu.push(v); }
  { let v = 0x11175c48u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175c3cu32; cpu.push(v); }
  { let v: u32 = 0x111945b8u32; cpu.ecx = v; }
  cpu.push(0x11073970); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073990); }
 let mut pc: u32 = 0x11073990;
 loop { match pc {
 0x11073990 => {
  { let v: u32 = 0x111945b8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110739a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110739a0); }
 let mut pc: u32 = 0x110739a0;
 loop { match pc {
 0x110739a0 => {
  cpu.push(0x110739a5); f_110739b0(cpu);
  pc = 0x110739e0; continue;
 }
 0x110739e0 => {
  { let v = 0x110739f0u32; cpu.push(v); }
  cpu.push(0x110739ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110739b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110739b0); }
 let mut pc: u32 = 0x110739b0;
 loop { match pc {
 0x110739b0 => {
  { let v = 0x11175d04u32; cpu.push(v); }
  { let v = 0x11175cbcu32; cpu.push(v); }
  { let v = 0x11175cb4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175cacu32; cpu.push(v); }
  { let v: u32 = 0x11194158u32; cpu.ecx = v; }
  cpu.push(0x110739d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110739f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110739f0); }
 let mut pc: u32 = 0x110739f0;
 loop { match pc {
 0x110739f0 => {
  { let v: u32 = 0x11194158u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073a00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073a00); }
 let mut pc: u32 = 0x11073a00;
 loop { match pc {
 0x11073a00 => {
  cpu.push(0x11073a05); f_11073a10(cpu);
  pc = 0x11073a40; continue;
 }
 0x11073a40 => {
  { let v = 0x11073a50u32; cpu.push(v); }
  cpu.push(0x11073a4a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073a10); }
 let mut pc: u32 = 0x11073a10;
 loop { match pc {
 0x11073a10 => {
  { let v = 0x11175d6cu32; cpu.push(v); }
  { let v = 0x11175d54u32; cpu.push(v); }
  { let v = 0x11175d4cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175d44u32; cpu.push(v); }
  { let v: u32 = 0x11193a70u32; cpu.ecx = v; }
  cpu.push(0x11073a30); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073a50); }
 let mut pc: u32 = 0x11073a50;
 loop { match pc {
 0x11073a50 => {
  { let v: u32 = 0x11193a70u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073a60); }
 let mut pc: u32 = 0x11073a60;
 loop { match pc {
 0x11073a60 => {
  cpu.push(0x11073a65); f_11073a70(cpu);
  pc = 0x11073a90; continue;
 }
 0x11073a90 => {
  { let v = 0x11073aa0u32; cpu.push(v); }
  cpu.push(0x11073a9a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073a70); }
 let mut pc: u32 = 0x11073a70;
 loop { match pc {
 0x11073a70 => {
  { let v = 0x11175d9cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175d94u32; cpu.push(v); }
  { let v: u32 = 0x11195148u32; cpu.ecx = v; }
  cpu.push(0x11073a8a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073aa0); }
 let mut pc: u32 = 0x11073aa0;
 loop { match pc {
 0x11073aa0 => {
  { let v: u32 = 0x11195148u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073ab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073ab0); }
 let mut pc: u32 = 0x11073ab0;
 loop { match pc {
 0x11073ab0 => {
  cpu.push(0x11073ab5); f_11073ac0(cpu);
  pc = 0x11073ae0; continue;
 }
 0x11073ae0 => {
  { let v = 0x11073af0u32; cpu.push(v); }
  cpu.push(0x11073aea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073ac0); }
 let mut pc: u32 = 0x11073ac0;
 loop { match pc {
 0x11073ac0 => {
  { let v = 0x11175de0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175dd4u32; cpu.push(v); }
  { let v: u32 = 0x111946a8u32; cpu.ecx = v; }
  cpu.push(0x11073ada); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073af0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073af0); }
 let mut pc: u32 = 0x11073af0;
 loop { match pc {
 0x11073af0 => {
  { let v: u32 = 0x111946a8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073b00); }
 let mut pc: u32 = 0x11073b00;
 loop { match pc {
 0x11073b00 => {
  cpu.push(0x11073b05); f_11073b10(cpu);
  pc = 0x11073b40; continue;
 }
 0x11073b40 => {
  { let v = 0x11073b50u32; cpu.push(v); }
  cpu.push(0x11073b4a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073b10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073b10); }
 let mut pc: u32 = 0x11073b10;
 loop { match pc {
 0x11073b10 => {
  { let v = 0x11175e34u32; cpu.push(v); }
  { let v = 0x11175e24u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175e18u32; cpu.push(v); }
  { let v: u32 = 0x111937f0u32; cpu.ecx = v; }
  cpu.push(0x11073b30); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073b50); }
 let mut pc: u32 = 0x11073b50;
 loop { match pc {
 0x11073b50 => {
  { let v: u32 = 0x111937f0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073b60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073b60); }
 let mut pc: u32 = 0x11073b60;
 loop { match pc {
 0x11073b60 => {
  cpu.push(0x11073b65); f_11073b70(cpu);
  pc = 0x11073ba0; continue;
 }
 0x11073ba0 => {
  { let v = 0x11073bb0u32; cpu.push(v); }
  cpu.push(0x11073baa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073b70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073b70); }
 let mut pc: u32 = 0x11073b70;
 loop { match pc {
 0x11073b70 => {
  { let v = 0x11175e84u32; cpu.push(v); }
  { let v = 0x11175e80u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175e74u32; cpu.push(v); }
  { let v: u32 = 0x11194748u32; cpu.ecx = v; }
  cpu.push(0x11073b90); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073bb0); }
 let mut pc: u32 = 0x11073bb0;
 loop { match pc {
 0x11073bb0 => {
  { let v: u32 = 0x11194748u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073bc0); }
 let mut pc: u32 = 0x11073bc0;
 loop { match pc {
 0x11073bc0 => {
  cpu.push(0x11073bc5); f_11073bd0(cpu);
  pc = 0x11073c00; continue;
 }
 0x11073c00 => {
  { let v = 0x11073c10u32; cpu.push(v); }
  cpu.push(0x11073c0a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073bd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073bd0); }
 let mut pc: u32 = 0x11073bd0;
 loop { match pc {
 0x11073bd0 => {
  { let v = 0x11175e84u32; cpu.push(v); }
  { let v = 0x11175e80u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175ec0u32; cpu.push(v); }
  { let v: u32 = 0x11195358u32; cpu.ecx = v; }
  cpu.push(0x11073bf0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073c10); }
 let mut pc: u32 = 0x11073c10;
 loop { match pc {
 0x11073c10 => {
  { let v: u32 = 0x11195358u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073c20); }
 let mut pc: u32 = 0x11073c20;
 loop { match pc {
 0x11073c20 => {
  cpu.push(0x11073c25); f_11073c30(cpu);
  pc = 0x11073c60; continue;
 }
 0x11073c60 => {
  { let v = 0x11073c70u32; cpu.push(v); }
  cpu.push(0x11073c6a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073c30); }
 let mut pc: u32 = 0x11073c30;
 loop { match pc {
 0x11073c30 => {
  { let v = 0x11175e84u32; cpu.push(v); }
  { let v = 0x11175e80u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175eccu32; cpu.push(v); }
  { let v: u32 = 0x11193cf8u32; cpu.ecx = v; }
  cpu.push(0x11073c50); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073c70); }
 let mut pc: u32 = 0x11073c70;
 loop { match pc {
 0x11073c70 => {
  { let v: u32 = 0x11193cf8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073c80); }
 let mut pc: u32 = 0x11073c80;
 loop { match pc {
 0x11073c80 => {
  cpu.push(0x11073c85); f_11073c90(cpu);
  pc = 0x11073cc0; continue;
 }
 0x11073cc0 => {
  { let v = 0x11073cd0u32; cpu.push(v); }
  cpu.push(0x11073cca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073c90); }
 let mut pc: u32 = 0x11073c90;
 loop { match pc {
 0x11073c90 => {
  { let v = 0x11175e84u32; cpu.push(v); }
  { let v = 0x11175e80u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11175ed8u32; cpu.push(v); }
  { let v: u32 = 0x11194888u32; cpu.ecx = v; }
  cpu.push(0x11073cb0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073cd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073cd0); }
 let mut pc: u32 = 0x11073cd0;
 loop { match pc {
 0x11073cd0 => {
  { let v: u32 = 0x11194888u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073ce0); }
 let mut pc: u32 = 0x11073ce0;
 loop { match pc {
 0x11073ce0 => {
  cpu.push(0x11073ce5); f_11073cf0(cpu);
  pc = 0x11073d20; continue;
 }
 0x11073d20 => {
  { let v = 0x11073d30u32; cpu.push(v); }
  cpu.push(0x11073d2a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073cf0); }
 let mut pc: u32 = 0x11073cf0;
 loop { match pc {
 0x11073cf0 => {
  { let v = 0x11175f28u32; cpu.push(v); }
  { let v = 0x11175ee4u32; cpu.push(v); }
  { let v = 0x1116b49cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11174270u32; cpu.push(v); }
  { let v: u32 = 0x11194068u32; cpu.ecx = v; }
  cpu.push(0x11073d10); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073d30); }
 let mut pc: u32 = 0x11073d30;
 loop { match pc {
 0x11073d30 => {
  { let v: u32 = 0x11194068u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073d40); }
 let mut pc: u32 = 0x11073d40;
 loop { match pc {
 0x11073d40 => {
  cpu.push(0x11073d45); f_11073d50(cpu);
  pc = 0x11073d80; continue;
 }
 0x11073d80 => {
  { let v = 0x11073d90u32; cpu.push(v); }
  cpu.push(0x11073d8a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073d50); }
 let mut pc: u32 = 0x11073d50;
 loop { match pc {
 0x11073d50 => {
  { let v = 0x11176020u32; cpu.push(v); }
  { let v = 0x11175ee4u32; cpu.push(v); }
  { let v = 0x1116b49cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176010u32; cpu.push(v); }
  { let v: u32 = 0x11194d88u32; cpu.ecx = v; }
  cpu.push(0x11073d70); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073d90); }
 let mut pc: u32 = 0x11073d90;
 loop { match pc {
 0x11073d90 => {
  { let v: u32 = 0x11194d88u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073da0); }
 let mut pc: u32 = 0x11073da0;
 loop { match pc {
 0x11073da0 => {
  cpu.push(0x11073da5); f_11073db0(cpu);
  pc = 0x11073de0; continue;
 }
 0x11073de0 => {
  { let v = 0x11073df0u32; cpu.push(v); }
  cpu.push(0x11073dea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073db0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073db0); }
 let mut pc: u32 = 0x11073db0;
 loop { match pc {
 0x11073db0 => {
  { let v = 0x11176338u32; cpu.push(v); }
  { let v = 0x11175ee4u32; cpu.push(v); }
  { let v = 0x1116b49cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176330u32; cpu.push(v); }
  { let v: u32 = 0x111949c8u32; cpu.ecx = v; }
  cpu.push(0x11073dd0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073df0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073df0); }
 let mut pc: u32 = 0x11073df0;
 loop { match pc {
 0x11073df0 => {
  { let v: u32 = 0x111949c8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073e00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073e00); }
 let mut pc: u32 = 0x11073e00;
 loop { match pc {
 0x11073e00 => {
  cpu.push(0x11073e05); f_11073e10(cpu);
  pc = 0x11073e40; continue;
 }
 0x11073e40 => {
  { let v = 0x11073e50u32; cpu.push(v); }
  cpu.push(0x11073e4a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073e10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073e10); }
 let mut pc: u32 = 0x11073e10;
 loop { match pc {
 0x11073e10 => {
  { let v = 0x11176404u32; cpu.push(v); }
  { let v = 0x11175ee4u32; cpu.push(v); }
  { let v = 0x1116b49cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111763fcu32; cpu.push(v); }
  { let v: u32 = 0x11194fb8u32; cpu.ecx = v; }
  cpu.push(0x11073e30); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073e50); }
 let mut pc: u32 = 0x11073e50;
 loop { match pc {
 0x11073e50 => {
  { let v: u32 = 0x11194fb8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073e60); }
 let mut pc: u32 = 0x11073e60;
 loop { match pc {
 0x11073e60 => {
  cpu.push(0x11073e65); f_11073e70(cpu);
  pc = 0x11073e90; continue;
 }
 0x11073e90 => {
  { let v = 0x11073ea0u32; cpu.push(v); }
  cpu.push(0x11073e9a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073e70); }
 let mut pc: u32 = 0x11073e70;
 loop { match pc {
 0x11073e70 => {
  { let v = 0x1117649cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176494u32; cpu.push(v); }
  { let v: u32 = 0x11194248u32; cpu.ecx = v; }
  cpu.push(0x11073e8a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073ea0); }
 let mut pc: u32 = 0x11073ea0;
 loop { match pc {
 0x11073ea0 => {
  { let v: u32 = 0x11194248u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073eb0); }
 let mut pc: u32 = 0x11073eb0;
 loop { match pc {
 0x11073eb0 => {
  cpu.push(0x11073eb5); f_11073ec0(cpu);
  pc = 0x11073ef0; continue;
 }
 0x11073ef0 => {
  { let v = 0x11073f00u32; cpu.push(v); }
  cpu.push(0x11073efa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073ec0); }
 let mut pc: u32 = 0x11073ec0;
 loop { match pc {
 0x11073ec0 => {
  { let v = 0x111764f4u32; cpu.push(v); }
  { let v = 0x111764dcu32; cpu.push(v); }
  { let v = 0x1116b41cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111764ccu32; cpu.push(v); }
  { let v: u32 = 0x11194108u32; cpu.ecx = v; }
  cpu.push(0x11073ee0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073f00); }
 let mut pc: u32 = 0x11073f00;
 loop { match pc {
 0x11073f00 => {
  { let v: u32 = 0x11194108u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073f10); }
 let mut pc: u32 = 0x11073f10;
 loop { match pc {
 0x11073f10 => {
  cpu.push(0x11073f15); f_11073f20(cpu);
  pc = 0x11073f50; continue;
 }
 0x11073f50 => {
  { let v = 0x11073f60u32; cpu.push(v); }
  cpu.push(0x11073f5a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073f20); }
 let mut pc: u32 = 0x11073f20;
 loop { match pc {
 0x11073f20 => {
  { let v = 0x11176550u32; cpu.push(v); }
  { let v = 0x1117652cu32; cpu.push(v); }
  { let v = 0x11176528u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116fb5cu32; cpu.push(v); }
  { let v: u32 = 0x11193930u32; cpu.ecx = v; }
  cpu.push(0x11073f40); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073f60); }
 let mut pc: u32 = 0x11073f60;
 loop { match pc {
 0x11073f60 => {
  { let v: u32 = 0x11193930u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073f70); }
 let mut pc: u32 = 0x11073f70;
 loop { match pc {
 0x11073f70 => {
  cpu.push(0x11073f75); f_11073f80(cpu);
  pc = 0x11073fb0; continue;
 }
 0x11073fb0 => {
  { let v = 0x11073fc0u32; cpu.push(v); }
  cpu.push(0x11073fba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073f80); }
 let mut pc: u32 = 0x11073f80;
 loop { match pc {
 0x11073f80 => {
  { let v = 0x111767a0u32; cpu.push(v); }
  { let v = 0x1117652cu32; cpu.push(v); }
  { let v = 0x11176528u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176790u32; cpu.push(v); }
  { let v: u32 = 0x11194ab8u32; cpu.ecx = v; }
  cpu.push(0x11073fa0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073fc0); }
 let mut pc: u32 = 0x11073fc0;
 loop { match pc {
 0x11073fc0 => {
  { let v: u32 = 0x11194ab8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073fd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073fd0); }
 let mut pc: u32 = 0x11073fd0;
 loop { match pc {
 0x11073fd0 => {
  cpu.push(0x11073fd5); f_11073fe0(cpu);
  pc = 0x11074000; continue;
 }
 0x11074000 => {
  { let v = 0x11074010u32; cpu.push(v); }
  cpu.push(0x1107400a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11073fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11073fe0); }
 let mut pc: u32 = 0x11073fe0;
 loop { match pc {
 0x11073fe0 => {
  { let v = 0x11176a08u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111769fcu32; cpu.push(v); }
  { let v: u32 = 0x11195058u32; cpu.ecx = v; }
  cpu.push(0x11073ffa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074010(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074010); }
 let mut pc: u32 = 0x11074010;
 loop { match pc {
 0x11074010 => {
  { let v: u32 = 0x11195058u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074020); }
 let mut pc: u32 = 0x11074020;
 loop { match pc {
 0x11074020 => {
  cpu.push(0x11074025); f_11074030(cpu);
  pc = 0x11074060; continue;
 }
 0x11074060 => {
  { let v = 0x11074070u32; cpu.push(v); }
  cpu.push(0x1107406a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074030); }
 let mut pc: u32 = 0x11074030;
 loop { match pc {
 0x11074030 => {
  { let v = 0x11176a40u32; cpu.push(v); }
  { let v = 0x11176a34u32; cpu.push(v); }
  { let v = 0x1116b6e4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176a28u32; cpu.push(v); }
  { let v: u32 = 0x11194d38u32; cpu.ecx = v; }
  cpu.push(0x11074050); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074070); }
 let mut pc: u32 = 0x11074070;
 loop { match pc {
 0x11074070 => {
  { let v: u32 = 0x11194d38u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074080); }
 let mut pc: u32 = 0x11074080;
 loop { match pc {
 0x11074080 => {
  cpu.push(0x11074085); f_11074090(cpu);
  pc = 0x110740b0; continue;
 }
 0x110740b0 => {
  { let v = 0x110740c0u32; cpu.push(v); }
  cpu.push(0x110740ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074090); }
 let mut pc: u32 = 0x11074090;
 loop { match pc {
 0x11074090 => {
  { let v = 0x11176aa0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176a8cu32; cpu.push(v); }
  { let v: u32 = 0x11194dd8u32; cpu.ecx = v; }
  cpu.push(0x110740aa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110740c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110740c0); }
 let mut pc: u32 = 0x110740c0;
 loop { match pc {
 0x110740c0 => {
  { let v: u32 = 0x11194dd8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110740d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110740d0); }
 let mut pc: u32 = 0x110740d0;
 loop { match pc {
 0x110740d0 => {
  cpu.push(0x110740d5); f_110740e0(cpu);
  pc = 0x11074110; continue;
 }
 0x11074110 => {
  { let v = 0x11074120u32; cpu.push(v); }
  cpu.push(0x1107411a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110740e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110740e0); }
 let mut pc: u32 = 0x110740e0;
 loop { match pc {
 0x110740e0 => {
  { let v = 0x11176af4u32; cpu.push(v); }
  { let v = 0x11176ae8u32; cpu.push(v); }
  { let v = 0x11176ae4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176ad0u32; cpu.push(v); }
  { let v: u32 = 0x11194c98u32; cpu.ecx = v; }
  cpu.push(0x11074100); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074120); }
 let mut pc: u32 = 0x11074120;
 loop { match pc {
 0x11074120 => {
  { let v: u32 = 0x11194c98u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074130); }
 let mut pc: u32 = 0x11074130;
 loop { match pc {
 0x11074130 => {
  cpu.push(0x11074135); f_11074140(cpu);
  pc = 0x11074160; continue;
 }
 0x11074160 => {
  { let v = 0x11074170u32; cpu.push(v); }
  cpu.push(0x1107416a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074140); }
 let mut pc: u32 = 0x11074140;
 loop { match pc {
 0x11074140 => {
  { let v = 0x11176b34u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176b24u32; cpu.push(v); }
  { let v: u32 = 0x111946f8u32; cpu.ecx = v; }
  cpu.push(0x1107415a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074170); }
 let mut pc: u32 = 0x11074170;
 loop { match pc {
 0x11074170 => {
  { let v: u32 = 0x111946f8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074180); }
 let mut pc: u32 = 0x11074180;
 loop { match pc {
 0x11074180 => {
  cpu.push(0x11074185); f_11074190(cpu);
  pc = 0x110741b0; continue;
 }
 0x110741b0 => {
  { let v = 0x110741c0u32; cpu.push(v); }
  cpu.push(0x110741ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074190); }
 let mut pc: u32 = 0x11074190;
 loop { match pc {
 0x11074190 => {
  { let v = 0x11176b98u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176b84u32; cpu.push(v); }
  { let v: u32 = 0x111953f8u32; cpu.ecx = v; }
  cpu.push(0x110741aa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110741c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110741c0); }
 let mut pc: u32 = 0x110741c0;
 loop { match pc {
 0x110741c0 => {
  { let v: u32 = 0x111953f8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110741d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110741d0); }
 let mut pc: u32 = 0x110741d0;
 loop { match pc {
 0x110741d0 => {
  cpu.push(0x110741d5); f_110741e0(cpu);
  pc = 0x11074210; continue;
 }
 0x11074210 => {
  { let v = 0x11074220u32; cpu.push(v); }
  cpu.push(0x1107421a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110741e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110741e0); }
 let mut pc: u32 = 0x110741e0;
 loop { match pc {
 0x110741e0 => {
  { let v = 0x11176c14u32; cpu.push(v); }
  { let v = 0x11176c00u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176bf4u32; cpu.push(v); }
  { let v: u32 = 0x11193e88u32; cpu.ecx = v; }
  cpu.push(0x11074200); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074220); }
 let mut pc: u32 = 0x11074220;
 loop { match pc {
 0x11074220 => {
  { let v: u32 = 0x11193e88u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074230); }
 let mut pc: u32 = 0x11074230;
 loop { match pc {
 0x11074230 => {
  cpu.push(0x11074235); f_11074240(cpu);
  pc = 0x11074260; continue;
 }
 0x11074260 => {
  { let v = 0x11074270u32; cpu.push(v); }
  cpu.push(0x1107426a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074240); }
 let mut pc: u32 = 0x11074240;
 loop { match pc {
 0x11074240 => {
  { let v = 0x11176c54u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176c48u32; cpu.push(v); }
  { let v: u32 = 0x11195268u32; cpu.ecx = v; }
  cpu.push(0x1107425a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074270); }
 let mut pc: u32 = 0x11074270;
 loop { match pc {
 0x11074270 => {
  { let v: u32 = 0x11195268u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074280); }
 let mut pc: u32 = 0x11074280;
 loop { match pc {
 0x11074280 => {
  cpu.push(0x11074285); f_11074290(cpu);
  pc = 0x110742b0; continue;
 }
 0x110742b0 => {
  { let v = 0x110742c0u32; cpu.push(v); }
  cpu.push(0x110742ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074290); }
 let mut pc: u32 = 0x11074290;
 loop { match pc {
 0x11074290 => {
  { let v = 0x11176c98u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11176c84u32; cpu.push(v); }
  { let v: u32 = 0x11195448u32; cpu.ecx = v; }
  cpu.push(0x110742aa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110742c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110742c0); }
 let mut pc: u32 = 0x110742c0;
 loop { match pc {
 0x110742c0 => {
  { let v: u32 = 0x11195448u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110742d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110742d0); }
 let mut pc: u32 = 0x110742d0;
 loop { match pc {
 0x110742d0 => {
  cpu.push(0x110742d5); f_110742e0(cpu);
  pc = 0x11074310; continue;
 }
 0x11074310 => {
  { let v = 0x11074320u32; cpu.push(v); }
  cpu.push(0x1107431a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110742e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110742e0); }
 let mut pc: u32 = 0x110742e0;
 loop { match pc {
 0x110742e0 => {
  { let v = 0x194u32; cpu.push(v); }
  { let v = 0x11074340u32; cpu.push(v); }
  { let v = 0x11173ec8u32; cpu.push(v); }
  { let v = 0x111702ecu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1116f1f4u32; cpu.push(v); }
  { let v: u32 = 0x11195238u32; cpu.ecx = v; }
  cpu.push(0x11074305); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074320); }
 let mut pc: u32 = 0x11074320;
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
 0x11074320 => {
  { let v: u8 = cpu.r8(0x11193cf0u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107433e; continue; }
  pc = 0x1107432c; continue;
 }
 0x1107432c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x11193cf0u32, v); }
  { let v: u32 = 0x11195238u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x1107433e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074340); }
 let mut pc: u32 = 0x11074340;
 loop { match pc {
 0x11074340 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a16bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x194u32; cpu.push(v); }
  cpu.push(0x11074360); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11074389; continue; }
  pc = 0x11074373; continue;
 }
 0x11074373 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107437a); f_11074900(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11074389 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110743a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110743a0); }
 let mut pc: u32 = 0x110743a0;
 loop { match pc {
 0x110743a0 => {
  { let v: u32 = 0x11195238u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110743b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110743b0); }
 let mut pc: u32 = 0x110743b0;
 loop { match pc {
 0x110743b0 => {
  pc = 0x110743c0; continue;
 }
 0x110743c0 => {
  { let v: u32 = 0x11079d20u32; cpu.w32(0x11173f34u32, v); }
  { let v: u32 = 0x11193840u32; cpu.w32(0x11173f38u32, v); }
  { let v: u32 = 0x1107a110u32; cpu.w32(0x11173f3cu32, v); }
  { let v: u32 = 0x11194b58u32; cpu.w32(0x11173f40u32, v); }
  { let v: u32 = 0x1107a640u32; cpu.w32(0x11173f44u32, v); }
  { let v: u32 = 0x11193890u32; cpu.w32(0x11173f48u32, v); }
  { let v: u32 = 0x1107a6b0u32; cpu.w32(0x11173f4cu32, v); }
  { let v: u32 = 0x11194798u32; cpu.w32(0x11173f50u32, v); }
  { let v: u32 = 0x1107a810u32; cpu.w32(0x11173f54u32, v); }
  { let v: u32 = 0x11194a18u32; cpu.w32(0x11173f58u32, v); }
  { let v: u32 = 0x1107a8f0u32; cpu.w32(0x11173f5cu32, v); }
  { let v: u32 = 0x111951e8u32; cpu.w32(0x11173f60u32, v); }
  { let v: u32 = 0x1107a9c0u32; cpu.w32(0x11173f64u32, v); }
  { let v: u32 = 0x11195308u32; cpu.w32(0x11173f68u32, v); }
  { let v: u32 = 0x1107aa40u32; cpu.w32(0x11173f6cu32, v); }
  { let v: u32 = 0x11195008u32; cpu.w32(0x11173f70u32, v); }
  { let v: u32 = 0x1107aac0u32; cpu.w32(0x11173f74u32, v); }
  { let v: u32 = 0x11194f18u32; cpu.w32(0x11173f78u32, v); }
  { let v: u32 = 0x1107ab50u32; cpu.w32(0x11173f7cu32, v); }
  { let v: u32 = 0x11194838u32; cpu.w32(0x11173f80u32, v); }
  { let v: u32 = 0x1107abc0u32; cpu.w32(0x11173f84u32, v); }
  { let v: u32 = 0x11193980u32; cpu.w32(0x11173f88u32, v); }
  { let v: u32 = 0x1107ac30u32; cpu.w32(0x11173f8cu32, v); }
  { let v: u32 = 0x11194ba8u32; cpu.w32(0x11173f90u32, v); }
  { let v: u32 = 0x1107aca0u32; cpu.w32(0x11173f94u32, v); }
  { let v: u32 = 0x111952b8u32; cpu.w32(0x11173f98u32, v); }
  { let v: u32 = 0x11030660u32; cpu.w32(0x11173f9cu32, v); }
  { let v: u32 = 0x111948d8u32; cpu.w32(0x11173fa0u32, v); }
  { let v: u32 = 0x11079510u32; cpu.w32(0x11173fa4u32, v); }
  { let v: u32 = 0x11194ec8u32; cpu.w32(0x11173fa8u32, v); }
  { let v: u32 = 0x1107afc0u32; cpu.w32(0x11173facu32, v); }
  { let v: u32 = 0x111950f8u32; cpu.w32(0x11173fb0u32, v); }
  { let v: u32 = 0x1107b1e0u32; cpu.w32(0x11173fb4u32, v); }
  { let v: u32 = 0x11194658u32; cpu.w32(0x11173fb8u32, v); }
  { let v: u32 = 0x1107b170u32; cpu.w32(0x11173fbcu32, v); }
  { let v: u32 = 0x11194428u32; cpu.w32(0x11173fc0u32, v); }
  { let v: u32 = 0x11079770u32; cpu.w32(0x11173fc4u32, v); }
  { let v: u32 = 0x11194ce8u32; cpu.w32(0x11173fc8u32, v); }
  { let v: u32 = 0x11079d00u32; cpu.w32(0x11173fccu32, v); }
  { let v: u32 = 0x11193ac0u32; cpu.w32(0x11173fd0u32, v); }
  { let v: u32 = 0x11077920u32; cpu.w32(0x11173fd4u32, v); }
  { let v: u32 = 0x11193a70u32; cpu.w32(0x11173fd8u32, v); }
  { let v: u32 = 0x1107a190u32; cpu.w32(0x11173fdcu32, v); }
  { let v: u32 = 0x11195148u32; cpu.w32(0x11173fe0u32, v); }
  { let v: u32 = 0x1107a360u32; cpu.w32(0x11173fe4u32, v); }
  { let v: u32 = 0x111946a8u32; cpu.w32(0x11173fe8u32, v); }
  { let v: u32 = 0x1107a390u32; cpu.w32(0x11173fecu32, v); }
  { let v: u32 = 0x11194748u32; cpu.w32(0x11173ff0u32, v); }
  { let v: u32 = 0x1107a3c0u32; cpu.w32(0x11173ff4u32, v); }
  { let v: u32 = 0x11195358u32; cpu.w32(0x11173ff8u32, v); }
  { let v: u32 = 0x1107a440u32; cpu.w32(0x11173ffcu32, v); }
  { let v: u32 = 0x11193cf8u32; cpu.w32(0x11174000u32, v); }
  { let v: u32 = 0x1107a4c0u32; cpu.w32(0x11174004u32, v); }
  { let v: u32 = 0x11194888u32; cpu.w32(0x11174008u32, v); }
  { let v: u32 = 0x1107a540u32; cpu.w32(0x1117400cu32, v); }
  { let v: u32 = 0x111937f0u32; cpu.w32(0x11174010u32, v); }
  { let v: u32 = 0x1107a5c0u32; cpu.w32(0x11174014u32, v); }
  { let v: u32 = 0x11194068u32; cpu.w32(0x11174018u32, v); }
  { let v: u32 = 0x1107b7b0u32; cpu.w32(0x1117401cu32, v); }
  { let v: u32 = 0x111949c8u32; cpu.w32(0x11174020u32, v); }
  { let v: u32 = 0x1107b970u32; cpu.w32(0x11174024u32, v); }
  { let v: u32 = 0x11194fb8u32; cpu.w32(0x11174028u32, v); }
  { let v: u32 = 0x1107bd40u32; cpu.w32(0x1117402cu32, v); }
  { let v: u32 = 0x11194d88u32; cpu.w32(0x11174030u32, v); }
  { let v: u32 = 0x1107bac0u32; cpu.w32(0x11174034u32, v); }
  { let v: u32 = 0x11194928u32; cpu.w32(0x11174038u32, v); }
  { let v: u32 = 0x1107bef0u32; cpu.w32(0x1117403cu32, v); }
  { let v: u32 = 0x11194978u32; cpu.w32(0x11174040u32, v); }
  { let v: u32 = 0x1107c3a0u32; cpu.w32(0x11174044u32, v); }
  { let v: u32 = 0x11193c50u32; cpu.w32(0x11174048u32, v); }
  { let v: u32 = 0x11076220u32; cpu.w32(0x1117404cu32, v); }
  { let v: u32 = 0x11193d98u32; cpu.w32(0x11174050u32, v); }
  { let v: u32 = 0x1107c480u32; cpu.w32(0x11174054u32, v); }
  { let v: u32 = 0x11193b10u32; cpu.w32(0x11174058u32, v); }
  { let v: u32 = 0x1107c6a0u32; cpu.w32(0x1117405cu32, v); }
  { let v: u32 = 0x111941f8u32; cpu.w32(0x11174060u32, v); }
  { let v: u32 = 0x1107cc50u32; cpu.w32(0x11174064u32, v); }
  { let v: u32 = 0x111944c8u32; cpu.w32(0x11174068u32, v); }
  { let v: u32 = 0x1107d070u32; cpu.w32(0x1117406cu32, v); }
  { let v: u32 = 0x111942e8u32; cpu.w32(0x11174070u32, v); }
  { let v: u32 = 0x1107d090u32; cpu.w32(0x11174074u32, v); }
  { let v: u32 = 0x1107dab0u32; cpu.eax = v; }
  { let v: u32 = 0x11194338u32; cpu.w32(0x11174078u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111740dcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x111740e4u32, v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x1107d0a0u32; cpu.w32(0x1117407cu32, v); }
  { let v: u32 = 0x11194b08u32; cpu.w32(0x11174080u32, v); }
  { let v: u32 = 0x1107d0b0u32; cpu.w32(0x11174084u32, v); }
  { let v: u32 = 0x11194a68u32; cpu.w32(0x11174088u32, v); }
  { let v: u32 = 0x1107d120u32; cpu.w32(0x1117408cu32, v); }
  { let v: u32 = 0x11194c48u32; cpu.w32(0x11174090u32, v); }
  { let v: u32 = 0x1107d140u32; cpu.w32(0x11174094u32, v); }
  { let v: u32 = 0x11194158u32; cpu.w32(0x11174098u32, v); }
  { let v: u32 = 0x1107d3e0u32; cpu.w32(0x1117409cu32, v); }
  { let v: u32 = 0x11193bb0u32; cpu.w32(0x111740a0u32, v); }
  { let v: u32 = 0x11075090u32; cpu.w32(0x111740a4u32, v); }
  { let v: u32 = 0x11193ca0u32; cpu.w32(0x111740a8u32, v); }
  { let v: u32 = 0x11075100u32; cpu.w32(0x111740acu32, v); }
  { let v: u32 = 0x111939d0u32; cpu.w32(0x111740b0u32, v); }
  { let v: u32 = 0x110762d0u32; cpu.w32(0x111740b4u32, v); }
  { let v: u32 = 0x11193b60u32; cpu.w32(0x111740b8u32, v); }
  { let v: u32 = 0x1107ebe0u32; cpu.w32(0x111740bcu32, v); }
  { let v: u32 = 0x11194248u32; cpu.w32(0x111740c0u32, v); }
  { let v: u32 = 0x1107d640u32; cpu.w32(0x111740c4u32, v); }
  { let v: u32 = 0x11194018u32; cpu.w32(0x111740c8u32, v); }
  { let v: u32 = 0x1107d7b0u32; cpu.w32(0x111740ccu32, v); }
  { let v: u32 = 0x11194108u32; cpu.w32(0x111740d0u32, v); }
  { let v: u32 = 0x1107d7c0u32; cpu.w32(0x111740d4u32, v); }
  { let v: u32 = 0x11193930u32; cpu.w32(0x111740d8u32, v); }
  { let v: u32 = 0x11194ab8u32; cpu.w32(0x111740e0u32, v); }
  { let v: u32 = 0x11195058u32; cpu.w32(0x111740e8u32, v); }
  { let v: u32 = 0x1107b660u32; cpu.w32(0x111740ecu32, v); }
  { let v: u32 = 0x11194d38u32; cpu.w32(0x111740f0u32, v); }
  { let v: u32 = 0x1107e210u32; cpu.w32(0x111740f4u32, v); }
  { let v: u32 = 0x111937a0u32; cpu.w32(0x111740f8u32, v); }
  { let v: u32 = 0x1107e640u32; cpu.w32(0x111740fcu32, v); }
  { let v: u32 = 0x11193e38u32; cpu.w32(0x11174100u32, v); }
  { let v: u32 = 0x1107e630u32; cpu.w32(0x11174104u32, v); }
  { let v: u32 = 0x11195198u32; cpu.w32(0x11174108u32, v); }
  { let v: u32 = 0x1107e960u32; cpu.w32(0x1117410cu32, v); }
  { let v: u32 = 0x11194478u32; cpu.w32(0x11174110u32, v); }
  { let v: u32 = 0x1107e950u32; cpu.w32(0x11174114u32, v); }
  { let v: u32 = 0x11194dd8u32; cpu.w32(0x11174118u32, v); }
  { let v: u32 = 0x1107e9c0u32; cpu.w32(0x1117411cu32, v); }
  { let v: u32 = 0x11194c98u32; cpu.w32(0x11174120u32, v); }
  { let v: u32 = 0x1107ae60u32; cpu.w32(0x11174124u32, v); }
  { let v: u32 = 0x111946f8u32; cpu.w32(0x11174128u32, v); }
  { let v: u32 = 0x1107ea20u32; cpu.w32(0x1117412cu32, v); }
  { let v: u32 = 0x111953f8u32; cpu.w32(0x11174130u32, v); }
  { let v: u32 = 0x1107ea80u32; cpu.w32(0x11174134u32, v); }
  { let v: u32 = 0x11195268u32; cpu.w32(0x11174138u32, v); }
  { let v: u32 = 0x1107eae0u32; cpu.w32(0x1117413cu32, v); }
  { let v: u32 = 0x11195448u32; cpu.w32(0x11174140u32, v); }
  { let v: u32 = 0x1107eb60u32; cpu.w32(0x11174144u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11174148u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1117414cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074900); }
 let mut pc: u32 = 0x11074900;
 loop { match pc {
 0x11074900 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a1e1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11074927); f_11065c60(cpu);
  { let v: u32 = 0x11154038u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11074943); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = 0x11cu32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x40u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x50u32.wrapping_add(cpu.esi), v); }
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
  { let v: u32 = cpu.ebx; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x88u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x90u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x94u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x98u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x9cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xa0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x110749e2); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x148u32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x130u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x134u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x138u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x13cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x140u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x144u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x11074a26); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x14cu32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x11074a46); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x150u32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x11074a66); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x170u32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x6u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531ecu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x11074a93); f_11006e90(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x111a81f0u32; cpu.ecx = v; }
  { let v: u8 = 0x7u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111545d0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11074aa9); f_1109c7b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1e8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x111a8204u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x111a8204u32, v); }
  cpu.push(0x11074ad4); f_11076860(cpu);
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11074ae0); f_1106b1e0(cpu);
  { let v: u32 = 0x1116df6cu32; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  if cpu.zf { pc = 0x11074b12; continue; }
  pc = 0x11074af5; continue;
 }
 0x11074af5 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = 0x1116df6cu32; cpu.push(v); }
  cpu.push(0x11074b0d); f_11139d8d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x11074b1a; continue;
 }
 0x11074b12 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x11074b1a; continue;
 }
 0x11074b1a => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11074b21); f_1100ba10(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xa8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x3f800000u32; cpu.w32(0xacu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xd4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xecu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x74u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x78u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x7cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3ffu32; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x2b8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x120u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x124u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x128u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1b0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x218u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x6u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x8u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x260u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xf0u32.wrapping_add(cpu.esi), v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11074c1e); f_11076fe0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6cu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11074c64); f_11077580(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11074c72); f_110768b0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x154u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x158u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x15cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x164u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x168u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x16cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11074ce9; continue; }
  pc = 0x11074ca3; continue;
 }
 0x11074ca3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if !cpu.zf { pc = 0x11074cce; continue; }
  pc = 0x11074caa; continue;
 }
 0x11074caa => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ecx)), cpu.ebp); }
  if !cpu.zf { pc = 0x11074cb4; continue; }
  pc = 0x11074caf; continue;
 }
 0x11074caf => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x11074ce6; continue;
 }
 0x11074cb4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x11074ce0; continue;
 }
 0x11074cce => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x11074ce0; continue;
 }
 0x11074ce0 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11074ce6; continue;
 }
 0x11074ce6 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11074ce9; continue;
 }
 0x11074ce9 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x180u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x184u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x188u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x18cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x114u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x118u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x190u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074d30); }
 let mut pc: u32 = 0x11074d30;
 loop { match pc {
 0x11074d30 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x11074d38); f_11074d50(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x11074d48; continue; }
  pc = 0x11074d3f; continue;
 }
 0x11074d3f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11074d45); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x11074d48; continue;
 }
 0x11074d48 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11074d50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11074d50); }
 let mut pc: u32 = 0x11074d50;
 loop { match pc {
 0x11074d50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a25cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111545d0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x6u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11074d8f); f_110d6770(cpu);
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u8 = 0x7u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x11074ded; continue; }
  pc = 0x11074d9e; continue;
 }
 0x11074d9e => {
  { cpu.sub32(cpu.r32(0x128u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x11074de3; continue; }
  pc = 0x11074da6; continue;
 }
 0x11074da6 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esp)), cpu.ebx); }
  if !cpu.zf { pc = 0x11074db7; continue; }
  pc = 0x11074dac; continue;
 }
 0x11074dac => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11074db7); f_11065390(cpu);
  pc = 0x11074db7; continue;
 }
 0x11074db7 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x11074dcf; continue; }
  pc = 0x11074dc3; continue;
 }
 0x11074dc3 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11074dcf); f_11065390(cpu);
  pc = 0x11074dcf; continue;
 }
 0x11074dcf => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x11074de3; continue;
 }
 0x11074de3 => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x11074d9e; continue; }
  pc = 0x11074ded; continue;
 }
 0x11074ded => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x11074e27; continue; }
  pc = 0x11074dfb; continue;
 }
 0x11074dfb => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11074e05; continue; }
  pc = 0x11074dff; continue;
 }
 0x11074dff => {
  { cpu.sub32(cpu.esi, cpu.r32(0x20u32.wrapping_add(cpu.esp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11074e15; continue; }
  pc = 0x11074e05; continue;
 }
 0x11074e05 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11074e12); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11074e15; continue;
 }
 0x11074e15 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x64u32.wrapping_add(cpu.edx)); cpu.push(0x11074e22); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11074dfb; continue; }
  pc = 0x11074e27; continue;
 }
 0x11074e27 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11074e38; continue; }
  pc = 0x11074e2f; continue;
 }
 0x11074e2f => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11074e35); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11074e38; continue;
 }
 0x11074e38 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11074e4b); f_1107e480(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11074e52); f_1107e8a0(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11074e59); f_1107b6e0(cpu);
  { let v: u32 = cpu.r32(0xf0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11074e69; continue;
 }
 0x11074e69 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11074f00; continue; }
  pc = 0x11074e75; continue;
 }
 0x11074e75 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3ffu32); }
  if cpu.zf { pc = 0x11074ef3; continue; }
  pc = 0x11074e7f; continue;
 }
 0x11074e7f => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x11074e8b; continue; }
  pc = 0x11074e83; continue;
 }
 0x11074e83 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x11074e9c; continue; }
  pc = 0x11074e8b; continue;
 }
 0x11074e8b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11074e99); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11074e9c; continue;
 }
 0x11074e9c => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11074eef; continue; }
  pc = 0x11074eb7; continue;
 }
 0x11074eb7 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11074ebe); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x8u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11074edc; continue; }
  pc = 0x11074ece; continue;
 }
 0x11074ece => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11074eda); f_110a01f0(cpu);
  pc = 0x11074ede; continue;
 }
 0x11074edc => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11074ede; continue;
 }
 0x11074ede => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x7u8; cpu.w8(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11074eef); f_110a26b0(cpu);
  pc = 0x11074eef; continue;
 }
 0x11074eef => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11074ef3; continue;
 }
 0x11074ef3 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x8u32); }
  if (cpu.sf != cpu.of) { pc = 0x11074e69; continue; }
  pc = 0x11074f00; continue;
 }
 0x11074f00 => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x14cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11074f28; continue; }
  pc = 0x11074f10; continue;
 }
 0x11074f10 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11074f28; continue; }
  pc = 0x11074f17; continue;
 }
 0x11074f17 => {
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11074f28; continue; }
  pc = 0x11074f21; continue;
 }
 0x11074f21 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11074f28); f_11139120(cpu);
  pc = 0x11074f28; continue;
 }
 0x11074f28 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x111a81f0u32; cpu.ecx = v; }
  cpu.push(0x11074f36); f_1109c960(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x6u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11074f4e; continue; }
  pc = 0x11074f45; continue;
 }
 0x11074f45 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11074f4b); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11074f4e; continue;
 }
 0x11074f4e => {
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x170u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x5u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x11074f80; continue; }
  pc = 0x11074f75; continue;
 }
 0x11074f75 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11074f7d); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x11074f80; continue;
 }
 0x11074f80 => {
  { let v: u32 = cpu.r32(0x150u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11074fa9; continue; }
  pc = 0x11074f8f; continue;
 }
 0x11074f8f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x11074fa3; continue; }
  pc = 0x11074f98; continue;
 }
 0x11074f98 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11074fa3; continue; }
  pc = 0x11074f9c; continue;
 }
 0x11074f9c => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11074fa3); f_11007780(cpu);
  pc = 0x11074fa3; continue;
 }
 0x11074fa3 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x150u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11074fa9; continue;
 }
 0x11074fa9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11074fca; continue; }
  pc = 0x11074fb4; continue;
 }
 0x11074fb4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x11074fc8; continue; }
  pc = 0x11074fbd; continue;
 }
 0x11074fbd => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11074fc8; continue; }
  pc = 0x11074fc1; continue;
 }
 0x11074fc1 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11074fc8); f_11007780(cpu);
  pc = 0x11074fc8; continue;
 }
 0x11074fc8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11074fca; continue;
 }
 0x11074fca => {
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x11074ff4; continue; }
  pc = 0x11074fda; continue;
 }
 0x11074fda => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x11074fee; continue; }
  pc = 0x11074fe3; continue;
 }
 0x11074fe3 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11074fee; continue; }
  pc = 0x11074fe7; continue;
 }
 0x11074fe7 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11074fee); f_11007780(cpu);
  pc = 0x11074fee; continue;
 }
 0x11074fee => {
  { let v: u32 = cpu.ebx; cpu.w32(0x148u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11074ff4; continue;
 }
 0x11074ff4 => {
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1107500e; continue; }
  pc = 0x11075003; continue;
 }
 0x11075003 => {
  cpu.push(0x11075008); f_11006d80(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x11cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1107500e; continue;
 }
 0x1107500e => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11075022; continue; }
  pc = 0x1107501a; continue;
 }
 0x1107501a => {
  cpu.push(0x1107501f); f_11006d80(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11075022; continue;
 }
 0x11075022 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11075031); f_110a2b70(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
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
pub fn f_11075050(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11075050); }
 let mut pc: u32 = 0x11075050;
 loop { match pc {
 0x11075050 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11075065; continue; }
  pc = 0x1107505a; continue;
 }
 0x1107505a => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x111a81f0u32; cpu.ecx = v; }
  cpu.push(0x11075065); f_1109c960(cpu);
  pc = 0x11075065; continue;
 }
 0x11075065 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x111a81f0u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x111a8200u32, v); }
  cpu.push(0x11075079); f_1109c7b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1e8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11075090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11075090); }
 let mut pc: u32 = 0x11075090;
 loop { match pc {
 0x11075090 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110750c9; continue; }
  pc = 0x110750a5; continue;
 }
 0x110750a5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110750c9; continue; }
  pc = 0x110750ac; continue;
 }
 0x110750ac => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110750bf; continue; }
  pc = 0x110750b0; continue;
 }
 0x110750b0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110750bc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110750bf; continue;
 }
 0x110750bf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110750c7); f_1109d800(cpu);
  pc = 0x110750dd; continue;
 }
 0x110750c9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110750d5); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x110750dd; continue;
 }
 0x110750dd => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x278u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110750ee); f_1113a430(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11075100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11075100); }
 let mut pc: u32 = 0x11075100;
 loop { match pc {
 0x11075100 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11075139; continue; }
  pc = 0x11075115; continue;
 }
 0x11075115 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11075139; continue; }
  pc = 0x1107511c; continue;
 }
 0x1107511c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107512f; continue; }
  pc = 0x11075120; continue;
 }
 0x11075120 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107512c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107512f; continue;
 }
 0x1107512f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11075137); f_1109daa0(cpu);
  pc = 0x1107514a; continue;
 }
 0x11075139 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11075145); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107514a; continue;
 }
 0x1107514a => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x11075164; continue; }
  pc = 0x11075152; continue;
 }
 0x11075152 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x4u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  pc = 0x11075164; continue;
 }
 0x11075164 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11075170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11075170); }
 let mut pc: u32 = 0x11075170;
 loop { match pc {
 0x11075170 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  if cpu.zf { pc = 0x1107520a; continue; }
  pc = 0x11075182; continue;
 }
 0x11075182 => {
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x148u32); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110751b5; continue; }
  pc = 0x11075192; continue;
 }
 0x11075192 => {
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
  cpu.push(0x110751ac); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x110752ce; continue;
 }
 0x110751b5 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110752f0; continue; }
  pc = 0x110751bd; continue;
 }
 0x110751bd => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110751c4); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x11075192; continue; }
  pc = 0x110751cc; continue;
 }
 0x110751cc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11075192; continue; }
  pc = 0x110751d5; continue;
 }
 0x110751d5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110751f1; continue; }
  pc = 0x110751e1; continue;
 }
 0x110751e1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110751e1; continue; }
  pc = 0x110751f1; continue;
 }
 0x110751f1 => {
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
 0x1107520a => {
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x148u32); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x1107523a; continue; }
  pc = 0x11075219; continue;
 }
 0x11075219 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11075223); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107523a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110752aa; continue; }
  pc = 0x11075240; continue;
 }
 0x11075240 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110752f0; continue; }
  pc = 0x1107524c; continue;
 }
 0x1107524c => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11075253); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110752aa; continue; }
  pc = 0x1107525e; continue;
 }
 0x1107525e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110752aa; continue; }
  pc = 0x1107526b; continue;
 }
 0x1107526b => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11075291; continue; }
  pc = 0x1107527e; continue;
 }
 0x1107527e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107527e; continue; }
  pc = 0x11075291; continue;
 }
 0x11075291 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110752aa => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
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
  cpu.push(0x110752c7); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  pc = 0x110752ce; continue;
 }
 0x110752ce => {
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
  pc = 0x110752f0; continue;
 }
 0x110752f0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11075300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11075300); }
 let mut pc: u32 = 0x11075300;
 loop { match pc {
 0x11075300 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x14cu32.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x11075332; continue; }
  pc = 0x1107531b; continue;
 }
 0x1107531b => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.edi); }
  if cpu.zf { pc = 0x11075332; continue; }
  pc = 0x11075320; continue;
 }
 0x11075320 => {
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x11075332; continue; }
  pc = 0x11075329; continue;
 }
 0x11075329 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11075332); f_11139120(cpu);
  pc = 0x11075332; continue;
 }
 0x11075332 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x11075406; continue; }
  pc = 0x1107533e; continue;
 }
 0x1107533e => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x24u8); }
  if !cpu.zf { pc = 0x11075344; continue; }
  pc = 0x11075343; continue;
 }
 0x11075343 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11075344; continue;
 }
 0x11075344 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x11075365; continue; }
  pc = 0x11075348; continue;
 }
 0x11075348 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11075352); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x110754db; continue;
 }
 0x11075365 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x11075390; continue; }
  pc = 0x1107536c; continue;
 }
 0x1107536c => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11075386); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x110754b8; continue;
 }
 0x11075390 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110754db; continue; }
  pc = 0x11075398; continue;
 }
 0x11075398 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1107539f); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110753e2; continue; }
  pc = 0x110753a8; continue;
 }
 0x110753a8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110753e2; continue; }
  pc = 0x110753b1; continue;
 }
 0x110753b1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110753ce; continue; }
  pc = 0x110753bd; continue;
 }
 0x110753bd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110753bd; continue; }
  pc = 0x110753ce; continue;
 }
 0x110753ce => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110754db; continue;
 }
 0x110753e2 => {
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
  cpu.push(0x110753fc); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x110754b8; continue;
 }
 0x11075406 => {
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11075348; continue; }
  pc = 0x11075413; continue;
 }
 0x11075413 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x1107542f; continue; }
  pc = 0x1107541a; continue;
 }
 0x1107541a => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110754a9; continue;
 }
 0x1107542f => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110754db; continue; }
  pc = 0x1107543b; continue;
 }
 0x1107543b => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11075442); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11075493; continue; }
  pc = 0x1107544e; continue;
 }
 0x1107544e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x11075493; continue; }
  pc = 0x1107545b; continue;
 }
 0x1107545b => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11075482; continue; }
  pc = 0x1107546e; continue;
 }
 0x1107546e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107546e; continue; }
  pc = 0x11075482; continue;
 }
 0x11075482 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110754db; continue;
 }
 0x11075493 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x110754a9; continue;
 }
 0x110754a9 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110754b0); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  pc = 0x110754b8; continue;
 }
 0x110754b8 => {
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
  pc = 0x110754db; continue;
 }
 0x110754db => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x11075603; continue; }
  pc = 0x110754e8; continue;
 }
 0x110754e8 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x11075603; continue; }
  pc = 0x110754f1; continue;
 }
 0x110754f1 => {
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x11075603; continue; }
  pc = 0x110754fe; continue;
 }
 0x110754fe => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), cpu.eax); }
  if !cpu.zf { pc = 0x110755f2; continue; }
  pc = 0x11075508; continue;
 }
 0x11075508 => {
  { let v: u32 = 0x11176cf0u32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11075561; continue; }
  pc = 0x11075515; continue;
 }
 0x11075515 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11075532); f_11116d20(cpu);
  { let v: u32 = 0x11176cf0u32; cpu.edi = v; }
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
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1107557e; continue;
 }
 0x11075561 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107556e); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1107557e; continue;
 }
 0x1107557e => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x11075589; continue;
 }
 0x11075589 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x110755b1; continue; }
  pc = 0x11075593; continue;
 }
 0x11075593 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x110755ad; continue; }
  pc = 0x11075597; continue;
 }
 0x11075597 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x110755b1; continue; }
  pc = 0x110755a3; continue;
 }
 0x110755a3 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x11075589; continue; }
  pc = 0x110755ad; continue;
 }
 0x110755ad => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110755b6; continue;
 }
 0x110755b1 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110755b6; continue;
 }
 0x110755b6 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110755c6; continue; }
  pc = 0x110755bf; continue;
 }
 0x110755bf => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110755c6); f_11006d80(cpu);
  pc = 0x110755c6; continue;
 }
 0x110755c6 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x110755f2; continue; }
  pc = 0x110755ca; continue;
 }
 0x110755ca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11176cc4u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110755db); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = 0x11176cf0u32; cpu.push(v); }
  cpu.push(0x110755ea); f_110022a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110755f2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x11075603); f_11139100(cpu);
  pc = 0x11075603; continue;
 }
 0x11075603 => {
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
pub fn f_11075610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11075610); }
 let mut pc: u32 = 0x11075610;
 loop { match pc {
 0x11075610 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  if cpu.zf { pc = 0x110756aa; continue; }
  pc = 0x11075622; continue;
 }
 0x11075622 => {
  { let v: u32 = cpu.r32(0x150u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x150u32); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11075655; continue; }
  pc = 0x11075632; continue;
 }
 0x11075632 => {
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
  cpu.push(0x1107564c); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x1107576e; continue;
 }
 0x11075655 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x11075790; continue; }
  pc = 0x1107565d; continue;
 }
 0x1107565d => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11075664); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x11075632; continue; }
  pc = 0x1107566c; continue;
 }
 0x1107566c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11075632; continue; }
  pc = 0x11075675; continue;
 }
 0x11075675 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11075691; continue; }
  pc = 0x11075681; continue;
 }
 0x11075681 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11075681; continue; }
  pc = 0x11075691; continue;
 }
 0x11075691 => {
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
 0x110756aa => {
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x150u32); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x110756da; continue; }
  pc = 0x110756b9; continue;
 }
 0x110756b9 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110756c3); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110756da => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107574a; continue; }
  pc = 0x110756e0; continue;
 }
 0x110756e0 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x11075790; continue; }
  pc = 0x110756ec; continue;
 }
 0x110756ec => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110756f3); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1107574a; continue; }
  pc = 0x110756fe; continue;
 }
 0x110756fe => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x1107574a; continue; }
  pc = 0x1107570b; continue;
 }
 0x1107570b => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11075731; continue; }
  pc = 0x1107571e; continue;
 }
 0x1107571e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107571e; continue; }
  pc = 0x11075731; continue;
 }
 0x11075731 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107574a => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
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
  cpu.push(0x11075767); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  pc = 0x1107576e; continue;
 }
 0x1107576e => {
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
  pc = 0x11075790; continue;
 }
 0x11075790 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110757a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110757a0); }
 let mut pc: u32 = 0x110757a0;
 loop { match pc {
 0x110757a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a296u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x40u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110757d1); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1107582c; continue; }
  pc = 0x110757e7; continue;
 }
 0x110757e7 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x112cd7bcu32)); }
  if !cpu.zf { pc = 0x1107582c; continue; }
  pc = 0x110757ef; continue;
 }
 0x110757ef => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x11075e50; continue; }
  pc = 0x11075803; continue;
 }
 0x11075803 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x11075e50; continue; }
  pc = 0x11075818; continue;
 }
 0x11075818 => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x11075e50; continue; }
  pc = 0x11075820; continue;
 }
 0x11075820 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11075827); f_11007780(cpu);
  pc = 0x11075e50; continue;
 }
 0x1107582c => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if !cpu.zf { pc = 0x11075840; continue; }
  pc = 0x11075834; continue;
 }
 0x11075834 => {
  { let v: u32 = 0x1118fd24u32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x11075840; continue;
 }
 0x11075840 => {
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x1107586a; continue; }
  pc = 0x11075849; continue;
 }
 0x11075849 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11075855); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x11075979; continue;
 }
 0x1107586a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x110758c3; continue; }
  pc = 0x11075872; continue;
 }
 0x11075872 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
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
  cpu.push(0x11075891); f_11116d20(cpu);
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
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x11075975; continue;
 }
 0x110758c3 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x11075979; continue; }
  pc = 0x110758cf; continue;
 }
 0x110758cf => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110758d8); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11075929; continue; }
  pc = 0x110758e5; continue;
 }
 0x110758e5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x11075929; continue; }
  pc = 0x110758f2; continue;
 }
 0x110758f2 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1107591a; continue; }
  pc = 0x11075905; continue;
 }
 0x11075905 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11075905; continue; }
  pc = 0x1107591a; continue;
 }
 0x1107591a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11075979; continue;
 }
 0x11075929 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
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
  cpu.push(0x11075948); f_11116d20(cpu);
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
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11075975; continue;
 }
 0x11075975 => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x11075979; continue;
 }
 0x11075979 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x11075ab8; continue; }
  pc = 0x1107598b; continue;
 }
 0x1107598b => {
  { let v = 0x2au32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11075993); f_1113a540(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11075ab8; continue; }
  pc = 0x1107599e; continue;
 }
 0x1107599e => {
  { let v = 0x7u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11176d24u32; cpu.push(v); }
  cpu.push(0x110759ab); f_11144d90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11075ab8; continue; }
  pc = 0x110759b6; continue;
 }
 0x110759b6 => {
  { let v = 0x1116ff4cu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110759c1); f_1113a1d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11075ab8; continue; }
  pc = 0x110759cc; continue;
 }
 0x110759cc => {
  { let v: u32 = 0x11176d24u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110759fa; continue; }
  pc = 0x110759d5; continue;
 }
 0x110759d5 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110759e1); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x11075ab8; continue;
 }
 0x110759fa => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11075a68; continue; }
  pc = 0x11075a02; continue;
 }
 0x11075a02 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x11176d24u32); }
  if cpu.zf { pc = 0x11075ab8; continue; }
  pc = 0x11075a0e; continue;
 }
 0x11075a0e => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11075a17); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x11176d24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11075a68; continue; }
  pc = 0x11075a24; continue;
 }
 0x11075a24 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x11176d24u32); }
  if cpu.cf { pc = 0x11075a68; continue; }
  pc = 0x11075a31; continue;
 }
 0x11075a31 => {
  { let v: u8 = cpu.r8(0x11176d24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x11176d24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11075a59; continue; }
  pc = 0x11075a44; continue;
 }
 0x11075a44 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x11176d24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11075a44; continue; }
  pc = 0x11075a59; continue;
 }
 0x11075a59 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11075ab8; continue;
 }
 0x11075a68 => {
  { let v: u32 = 0x11176d24u32; cpu.edi = v; }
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
  cpu.push(0x11075a87); f_11116d20(cpu);
  { let v: u32 = 0x11176d24u32; cpu.edi = v; }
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
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x11075ab8; continue;
 }
 0x11075ab8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11075ac2); f_11001fb0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x11075ad5); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196aa8u32); cpu.push(0x11075aeb); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196aa4u32); cpu.push(0x11075afb); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11075c01; continue; }
  pc = 0x11075b06; continue;
 }
 0x11075b06 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196ab4u32); cpu.push(0x11075b16); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x114u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11075bec; continue; }
  pc = 0x11075b2c; continue;
 }
 0x11075b2c => {
  { let v = 0x11193c50u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11075b38); f_110a2980(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11075b3f); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x1u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11075b5f; continue; }
  pc = 0x11075b4f; continue;
 }
 0x11075b4f => {
  { let v = 0x11193c50u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11075b5b); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11075b61; continue;
 }
 0x11075b5f => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11075b61; continue;
 }
 0x11075b61 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x11075bb1; continue; }
  pc = 0x11075b76; continue;
 }
 0x11075b76 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11075b7d); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u8 = 0x2u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11075ba0; continue; }
  pc = 0x11075b8f; continue;
 }
 0x11075b8f => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11075b9c); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11075ba2; continue;
 }
 0x11075ba0 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11075ba2; continue;
 }
 0x11075ba2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = 0x0u8; cpu.w8(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11075bb1); f_11028600(cpu);
  pc = 0x11075bb1; continue;
 }
 0x11075bb1 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11075bbb); f_11013cd0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x3u8; cpu.w8(0x5cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11075bcd); f_110287d0(cpu);
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11075bdb); f_11006f10(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xc0c00000u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11075bea); f_110a26b0(cpu);
  pc = 0x11075c1d; continue;
 }
 0x11075bec => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11075bff); f_11075e70(cpu);
  pc = 0x11075c1d; continue;
 }
 0x11075c01 => {
  { let v = 0x1116ff4cu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11075c0c); f_1113a1d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11075c1d; continue; }
  pc = 0x11075c13; continue;
 }
 0x11075c13 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x8u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x11075c1d; continue;
 }
 0x11075c1d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x11075c6a; continue; }
  pc = 0x11075c29; continue;
 }
 0x11075c29 => {
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x11075c6a; continue; }
  pc = 0x11075c33; continue;
 }
 0x11075c33 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11075c3a); f_11065e50(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11075c45; continue; }
  pc = 0x11075c3e; continue;
 }
 0x11075c3e => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11075c45); f_11065e40(cpu);
  pc = 0x11075c45; continue;
 }
 0x11075c45 => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11176cf8u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x11075c5e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11075c6a); f_110768b0(cpu);
  pc = 0x11075c6a; continue;
 }
 0x11075c6a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x200u32); cpu.eax = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11075cf9); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x98u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x9cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf32(0xa0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf32(0x9cu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf32(0x98u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x234u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf32(0x234u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x274u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196aa4u32); cpu.push(0x11075d7d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11075e3f; continue; }
  pc = 0x11075d88; continue;
 }
 0x11075d88 => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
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
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11075e3f; continue; }
  pc = 0x11075db9; continue;
 }
 0x11075db9 => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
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
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11075e3f; continue; }
  pc = 0x11075de6; continue;
 }
 0x11075de6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196ac0u32); cpu.push(0x11075e07); cpu.call(t);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11075e3a); f_1100ba30(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.push(0x11075e3f); cpu.call(t);
  pc = 0x11075e3f; continue;
 }
 0x11075e3f => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11075e50); f_11001840(cpu);
  pc = 0x11075e50; continue;
 }
 0x11075e50 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11075e70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11075e70); }
 let mut pc: u32 = 0x11075e70;
 loop { match pc {
 0x11075e70 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0x1114a2eeu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x164cu32; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  cpu.push(0x11075e8f); f_1113a080(cpu);
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.edi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11075eb1; continue; }
  pc = 0x11075ea4; continue;
 }
 0x11075ea4 => {
  { cpu.sub32(cpu.r32(0x1670u32.wrapping_add(cpu.esp)), cpu.ebx); }
  if cpu.zf { pc = 0x110761fb; continue; }
  pc = 0x11075eb1; continue;
 }
 0x11075eb1 => {
  { let v: u32 = cpu.r32(0x166cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x11196abcu32); cpu.push(0x11075ec4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110761fb; continue; }
  pc = 0x11075ecf; continue;
 }
 0x11075ecf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if cpu.zf { pc = 0x11075ee8; continue; }
  pc = 0x11075edc; continue;
 }
 0x11075edc => {
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xb8u32.wrapping_add(cpu.eax), v); }
  pc = 0x11075ef0; continue;
 }
 0x11075ee8 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x11075ef0; continue;
 }
 0x11075ef0 => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110761e9; continue; }
  pc = 0x11075f00; continue;
 }
 0x11075f00 => {
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x11075f08; continue;
 }
 0x11075f08 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11075f0f); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11075f34; continue; }
  pc = 0x11075f21; continue;
 }
 0x11075f21 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11075f2c); f_110a0c90(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11075f3a; continue;
 }
 0x11075f34 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  pc = 0x11075f3a; continue;
 }
 0x11075f3a => {
  { let v: u32 = cpu.r32(0x1670u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11075f6d; continue; }
  pc = 0x11075f50; continue;
 }
 0x11075f50 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x11075f6d; continue; }
  pc = 0x11075f56; continue;
 }
 0x11075f56 => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x110761cd; continue; }
  pc = 0x11075f5e; continue;
 }
 0x11075f5e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x11075f68); cpu.call(t);
  pc = 0x110761cd; continue;
 }
 0x11075f6d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110761c5; continue; }
  pc = 0x11075f80; continue;
 }
 0x11075f80 => {
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x11075f87; continue;
 }
 0x11075f87 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110760c8; continue; }
  pc = 0x11075f9c; continue;
 }
 0x11075f9c => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11075fa3); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11075fb6; continue; }
  pc = 0x11075faa; continue;
 }
 0x11075faa => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11075fb8; continue;
 }
 0x11075fb6 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11075fb8; continue;
 }
 0x11075fb8 => {
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x11076033; continue; }
  pc = 0x11075fd3; continue;
 }
 0x11075fd3 => {
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x11075fda); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x2u32; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107601f; continue; }
  pc = 0x11075ff0; continue;
 }
 0x11075ff0 => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1107600d); f_11139ec9(cpu);
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110760c6; continue;
 }
 0x1107601f => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110760c6; continue;
 }
 0x11076033 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107603e; continue; }
  pc = 0x1107603b; continue;
 }
 0x1107603b => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x1107603e; continue;
 }
 0x1107603e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11076051); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x3u32; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11076081; continue; }
  pc = 0x11076067; continue;
 }
 0x11076067 => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1107607f); f_11139ec9(cpu);
  pc = 0x11076083; continue;
 }
 0x11076081 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x11076083; continue;
 }
 0x11076083 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110760b5; continue; }
  pc = 0x11076099; continue;
 }
 0x11076099 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1107609b; continue;
 }
 0x1107609b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x110760aa); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107609b; continue; }
  pc = 0x110760b5; continue;
 }
 0x110760b5 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110760c2; continue; }
  pc = 0x110760b9; continue;
 }
 0x110760b9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110760c2); cpu.call(t);
  pc = 0x110760c2; continue;
 }
 0x110760c2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x110760c6; continue;
 }
 0x110760c6 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110760c8; continue;
 }
 0x110760c8 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110760d6); f_1109d270(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebx); }
  if !cpu.zf { pc = 0x110760f1; continue; }
  pc = 0x110760e8; continue;
 }
 0x110760e8 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110760f1); f_11028600(cpu);
  pc = 0x110760f1; continue;
 }
 0x110760f1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x11076106; continue; }
  pc = 0x110760fb; continue;
 }
 0x110760fb => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11076106); f_11028600(cpu);
  pc = 0x11076106; continue;
 }
 0x11076106 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = 0x40u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x3eu32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11076137); f_110021e0(cpu);
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11076158); f_1100ba10(cpu);
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11076189; continue; }
  pc = 0x11076180; continue;
 }
 0x11076180 => {
  cpu.push(0x11076185); f_11006d80(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  pc = 0x11076189; continue;
 }
 0x11076189 => {
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1664u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107619d); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x11075f87; continue; }
  pc = 0x110761bf; continue;
 }
 0x110761bf => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  pc = 0x110761c5; continue;
 }
 0x110761c5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110761cd); f_110a21f0(cpu);
  pc = 0x110761cd; continue;
 }
 0x110761cd => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2cu32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x11075f08; continue; }
  pc = 0x110761e9; continue;
 }
 0x110761e9 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x110761fb; continue; }
  pc = 0x110761f2; continue;
 }
 0x110761f2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb8u32.wrapping_add(cpu.edx), v); }
  pc = 0x110761fb; continue;
 }
 0x110761fb => {
  { let v: u32 = cpu.r32(0x165cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1658u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11076220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11076220); }
 let mut pc: u32 = 0x11076220;
 loop { match pc {
 0x11076220 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11076267; continue; }
  pc = 0x11076235; continue;
 }
 0x11076235 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11076267; continue; }
  pc = 0x1107623c; continue;
 }
 0x1107623c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107624f; continue; }
  pc = 0x11076240; continue;
 }
 0x11076240 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107624c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107624f; continue;
 }
 0x1107624f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11076257); f_1109daa0(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11076261); f_11075e70(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11076267 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11076273); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11076281); f_11075e70(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11076290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11076290); }
 let mut pc: u32 = 0x11076290;
 loop { match pc {
 0x11076290 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) | 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.ecx)), cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110762b8; continue; }
  pc = 0x110762b2; continue;
 }
 0x110762b2 => {
  { let v: u32 = cpu.or32(cpu.r32(0x1f8u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x1f8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110762b8; continue;
 }
 0x110762b8 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110762c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110762c0); }
 let mut pc: u32 = 0x110762c0;
 loop { match pc {
 0x110762c0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x110762c5); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110762d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110762d0); }
 let mut pc: u32 = 0x110762d0;
 loop { match pc {
 0x110762d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107630c; continue; }
  pc = 0x110762e6; continue;
 }
 0x110762e6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x1107630c; continue; }
  pc = 0x110762ed; continue;
 }
 0x110762ed => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x11076300; continue; }
  pc = 0x110762f1; continue;
 }
 0x110762f1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110762fd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11076300; continue;
 }
 0x11076300 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11076308); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11076320; continue;
 }
 0x1107630c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11076318); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x11076320; continue;
 }
 0x11076320 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x11cu32); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11076346; continue; }
  pc = 0x1107632a; continue;
 }
 0x1107632a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11076333); f_11116d20(cpu);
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
 0x11076346 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110763a1; continue; }
  pc = 0x1107634c; continue;
 }
 0x1107634c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110763e1; continue; }
  pc = 0x11076354; continue;
 }
 0x11076354 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107635b); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110763a1; continue; }
  pc = 0x11076363; continue;
 }
 0x11076363 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110763a1; continue; }
  pc = 0x1107636c; continue;
 }
 0x1107636c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11076388; continue; }
  pc = 0x11076378; continue;
 }
 0x11076378 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11076378; continue; }
  pc = 0x11076388; continue;
 }
 0x11076388 => {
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
 0x110763a1 => {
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
  cpu.push(0x110763bb); f_11116d20(cpu);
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
  pc = 0x110763e1; continue;
 }
 0x110763e1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110763f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110763f0); }
 let mut pc: u32 = 0x110763f0;
 loop { match pc {
 0x110763f0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a354u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x5cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11076434; continue; }
  pc = 0x1107641d; continue;
 }
 0x1107641d => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11076434; continue; }
  pc = 0x11076423; continue;
 }
 0x11076423 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1107642b); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11076432); f_1109d800(cpu);
  pc = 0x11076449; continue;
 }
 0x11076434 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x11076441); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x11076449; continue;
 }
 0x11076449 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1107666d; continue; }
  pc = 0x11076451; continue;
 }
 0x11076451 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x24u8); }
  if !cpu.zf { pc = 0x1107666d; continue; }
  pc = 0x1107645a; continue;
 }
 0x1107645a => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110764b3; continue; }
  pc = 0x11076465; continue;
 }
 0x11076465 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11076485); f_11116d20(cpu);
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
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
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110764d3; continue;
 }
 0x110764b3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x84u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110764c3); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110764d3; continue;
 }
 0x110764d3 => {
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.ecx = v; }
  { let v: u32 = 0x7cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110764e7); f_11138f20(cpu);
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11076506; continue; }
  pc = 0x110764fd; continue;
 }
 0x110764fd => {
  cpu.push(0x11076502); f_11006d80(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  pc = 0x11076506; continue;
 }
 0x11076506 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1107683e; continue; }
  pc = 0x1107651a; continue;
 }
 0x1107651a => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11076523; continue; }
  pc = 0x1107651e; continue;
 }
 0x1107651e => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xcu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11076533; continue; }
  pc = 0x11076523; continue;
 }
 0x11076523 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11076530); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11076533; continue;
 }
 0x11076533 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11076545); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x1u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11076568; continue; }
  pc = 0x11076558; continue;
 }
 0x11076558 => {
  { let v = 0x11193a20u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11076564); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107656a; continue;
 }
 0x11076568 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1107656a; continue;
 }
 0x1107656a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.edx & 0xfffffff3u32; cpu.edx = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11076593); f_110a1850(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107659b); f_110a1820(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xcu32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x8u8); }
  if !cpu.zf { pc = 0x110765ad; continue; }
  pc = 0x110765a8; continue;
 }
 0x110765a8 => {
  { let v: u32 = cpu.shr32(cpu.eax, 13u32); cpu.eax = v; }
  pc = 0x110765af; continue;
 }
 0x110765ad => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110765af; continue;
 }
 0x110765af => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 13u32); cpu.eax = v; }
  { let v: u32 = cpu.edx & 0x1fffu32; cpu.edx = v; }
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107660c; continue; }
  pc = 0x110765c7; continue;
 }
 0x110765c7 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110765ce); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x2u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110765f4; continue; }
  pc = 0x110765e3; continue;
 }
 0x110765e3 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110765f0); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110765f6; continue;
 }
 0x110765f4 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110765f6; continue;
 }
 0x110765f6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11076608); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x1107660c; continue;
 }
 0x1107660c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107661a); f_1109d4a0(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x1107662f); f_110287d0(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11076640); f_11001840(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11076651); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107665b); f_110a21f0(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107651a; continue; }
  pc = 0x11076668; continue;
 }
 0x11076668 => {
  pc = 0x1107683e; continue;
 }
 0x1107666d => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2au8); }
  if !cpu.zf { pc = 0x1107682f; continue; }
  pc = 0x11076676; continue;
 }
 0x11076676 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107667f); f_1108a440(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.esi; cpu.push(v); }
  if !cpu.zf { pc = 0x11076691; continue; }
  pc = 0x11076687; continue;
 }
 0x11076687 => {
  { let v = 0x11176d6cu32; cpu.push(v); }
  pc = 0x11076835; continue;
 }
 0x11076691 => {
  cpu.push(0x11076696); f_1113a013(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x110766a7; continue; }
  pc = 0x1107669f; continue;
 }
 0x1107669f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x110766b8; continue; }
  pc = 0x110766a7; continue;
 }
 0x110766a7 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110766b5); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110766b8; continue;
 }
 0x110766b8 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107681f; continue; }
  pc = 0x110766dc; continue;
 }
 0x110766dc => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110766e3); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = 0x5u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11076706; continue; }
  pc = 0x110766f6; continue;
 }
 0x110766f6 => {
  { let v = 0x11193a20u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11076702); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11076708; continue;
 }
 0x11076706 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11076708; continue;
 }
 0x11076708 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.edx & 0xfffffff3u32; cpu.edx = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11076730); f_110a1850(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11076738); f_110a1820(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xcu32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x8u8); }
  if !cpu.zf { pc = 0x1107674a; continue; }
  pc = 0x11076745; continue;
 }
 0x11076745 => {
  { let v: u32 = cpu.shr32(cpu.eax, 13u32); cpu.eax = v; }
  pc = 0x1107674c; continue;
 }
 0x1107674a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107674c; continue;
 }
 0x1107674c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x1fffu32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 13u32); cpu.eax = v; }
  { let v: u32 = cpu.edx | cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x110767a1; continue; }
  pc = 0x11076764; continue;
 }
 0x11076764 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x1107676b); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x6u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107678f; continue; }
  pc = 0x11076780; continue;
 }
 0x11076780 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1107678d); f_11028fc0(cpu);
  pc = 0x11076791; continue;
 }
 0x1107678f => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11076791; continue;
 }
 0x11076791 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110767a1); f_11028600(cpu);
  pc = 0x110767a1; continue;
 }
 0x110767a1 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110767af); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x7u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); }
  if !cpu.zf { pc = 0x110767c8; continue; }
  pc = 0x110767bf; continue;
 }
 0x110767bf => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110767c8); f_11028600(cpu);
  pc = 0x110767c8; continue;
 }
 0x110767c8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110767dd; continue; }
  pc = 0x110767d2; continue;
 }
 0x110767d2 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110767dd); f_11028600(cpu);
  pc = 0x110767dd; continue;
 }
 0x110767dd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110767f2); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.edi))); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x8u32; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11076806); f_11001840(cpu);
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11076813); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107681d); f_110a21f0(cpu);
  pc = 0x1107683e; continue;
 }
 0x1107681f => {
  { let v = 0x11176d4cu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107682a); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107683e; continue;
 }
 0x1107682f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11176d2cu32; cpu.push(v); }
  pc = 0x11076835; continue;
 }
 0x11076835 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107683b); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107683e; continue;
 }
 0x1107683e => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x68u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11076860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11076860); }
 let mut pc: u32 = 0x11076860;
 loop { match pc {
 0x11076860 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11076885; continue; }
  pc = 0x11076871; continue;
 }
 0x11076871 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x11153204u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x1a8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11076885 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107689a; continue; }
  pc = 0x11076892; continue;
 }
 0x11076892 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  pc = 0x1107689a; continue;
 }
 0x1107689a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x1a8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110768b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110768b0); }
 let mut pc: u32 = 0x110768b0;
 loop { match pc {
 0x110768b0 => {
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if !cpu.zf { pc = 0x1107695b; continue; }
  pc = 0x110768c6; continue;
 }
 0x110768c6 => {
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if !cpu.zf { pc = 0x1107695b; continue; }
  pc = 0x110768cf; continue;
 }
 0x110768cf => {
  { cpu.sub32(cpu.esi, cpu.r32(0x112cd7bcu32)); }
  if cpu.zf { pc = 0x1107695b; continue; }
  pc = 0x110768db; continue;
 }
 0x110768db => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11076924; continue; }
  pc = 0x110768e5; continue;
 }
 0x110768e5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11076924; continue; }
  pc = 0x110768ec; continue;
 }
 0x110768ec => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110768f3); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11076904; continue; }
  pc = 0x110768f9; continue;
 }
 0x110768f9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11076904; continue; }
  pc = 0x11076900; continue;
 }
 0x11076900 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x11076909; continue;
 }
 0x11076904 => {
  { let v: u32 = 0x1118fd20u32; cpu.eax = v; }
  pc = 0x11076909; continue;
 }
 0x11076909 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2au8); }
  if cpu.zf { pc = 0x1107695b; continue; }
  pc = 0x1107690e; continue;
 }
 0x1107690e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = 0x11176decu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107691d); f_1113a1d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107695b; continue; }
  pc = 0x11076924; continue;
 }
 0x11076924 => {
  { let v = cpu.rf32(0x88u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x84u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x80u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11176db4u32; cpu.push(v); }
  { let v = 0x11176da4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11076958); f_11065d70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x1107695b; continue;
 }
 0x1107695b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x264u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x264u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x11076983; continue; }
  pc = 0x11076977; continue;
 }
 0x11076977 => {
  { let v: u32 = cpu.r32(0x218u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110769b0; continue; }
  pc = 0x11076981; continue;
 }
 0x11076981 => {
  pc = 0x110769aa; continue;
 }
 0x11076983 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1107699b; continue; }
  pc = 0x11076987; continue;
 }
 0x11076987 => {
  { cpu.sub32(cpu.r32(0x218u32.wrapping_add(cpu.eax)), cpu.edi); }
  if !cpu.zf { pc = 0x110769b0; continue; }
  pc = 0x1107698f; continue;
 }
 0x1107698f => {
  { let v: u32 = 0x0u32; cpu.w32(0x218u32.wrapping_add(cpu.eax), v); }
  pc = 0x110769b0; continue;
 }
 0x1107699b => {
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x110769b0; continue; }
  pc = 0x110769a0; continue;
 }
 0x110769a0 => {
  { let v: u32 = cpu.r32(0x218u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110769b0; continue; }
  pc = 0x110769aa; continue;
 }
 0x110769aa => {
  { let v: u32 = cpu.edi; cpu.w32(0x218u32.wrapping_add(cpu.eax), v); }
  pc = 0x110769b0; continue;
 }
 0x110769b0 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110769b7); f_11076e30(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x1acu32.wrapping_add(cpu.esi)), 0x80u8); }
  if cpu.zf { pc = 0x110769db; continue; }
  pc = 0x110769d5; continue;
 }
 0x110769d5 => {
  { let v: u32 = cpu.or32(cpu.r32(0x1f8u32.wrapping_add(cpu.esi)), cpu.edi); cpu.w32(0x1f8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110769db; continue;
 }
 0x110769db => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110769f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110769f0); }
 let mut pc: u32 = 0x110769f0;
 loop { match pc {
 0x110769f0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x11076b3e; continue; }
  pc = 0x11076a06; continue;
 }
 0x11076a06 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(0x1c4u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11076a4f); f_110dd810(cpu);
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11076aa8); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x98u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x9cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x200u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20cu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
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
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf64(0x11153308u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x234u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x11076d69; continue;
 }
 0x11076b3e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x200u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11076bab; continue; }
  pc = 0x11076b52; continue;
 }
 0x11076b52 => {
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x204u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11076bab; continue; }
  pc = 0x11076b63; continue;
 }
 0x11076b63 => {
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x208u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11076bab; continue; }
  pc = 0x11076b74; continue;
 }
 0x11076b74 => {
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x20cu32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11076bab; continue; }
  pc = 0x11076b85; continue;
 }
 0x11076b85 => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x210u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11076bab; continue; }
  pc = 0x11076b96; continue;
 }
 0x11076b96 => {
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x214u32.wrapping_add(cpu.ecx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11076d85; continue; }
  pc = 0x11076bab; continue;
 }
 0x11076bab => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x38u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11076c02); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x98u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x200u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20cu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196aa4u32); cpu.push(0x11076c66); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11076d53; continue; }
  pc = 0x11076c71; continue;
 }
 0x11076c71 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196ac0u32); cpu.push(0x11076caa); cpu.call(t);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11076d16); f_110083b0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11076d42); f_11008400(cpu);
  { let v = cpu.st(0) * cpu.rf64(0x11153308u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x234u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  pc = 0x11076d69; continue;
 }
 0x11076d53 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11076d5a); f_11008400(cpu);
  { let v = cpu.st(0) * cpu.rf64(0x11153308u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x234u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  pc = 0x11076d69; continue;
 }
 0x11076d69 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.rf32(0x234u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x274u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x11076d85); f_11076e30(cpu);
  pc = 0x11076d85; continue;
 }
 0x11076d85 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11076d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11076d90); }
 let mut pc: u32 = 0x11076d90;
 loop { match pc {
 0x11076d90 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xb4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xb8u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xb0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xc0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xc4u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xbcu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xccu32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xd0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xc8u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11076e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11076e30); }
 let mut pc: u32 = 0x11076e30;
 loop { match pc {
 0x11076e30 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196a7cu32); cpu.push(0x11076e40); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x21cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x228u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x60u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x5cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x64u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x238u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3ffu32); }
  if cpu.zf { pc = 0x11076f39; continue; }
  pc = 0x11076f1b; continue;
 }
 0x11076f1b => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11197128u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x244u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x244u32.wrapping_add(cpu.esi), v); }
  pc = 0x11076f39; continue;
 }
 0x11076f39 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11076f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11076f40); }
 let mut pc: u32 = 0x11076f40;
 loop { match pc {
 0x11076f40 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = 0x130u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x11076fa0); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11076fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11076fb0); }
 let mut pc: u32 = 0x11076fb0;
 loop { match pc {
 0x11076fb0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x130u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.push(0x11076fd2); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11076fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11076fe0); }
 let mut pc: u32 = 0x11076fe0;
 loop { match pc {
 0x11076fe0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x128u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x1107707d; continue; }
  pc = 0x11076ff4; continue;
 }
 0x11076ff4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x130u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x12cu32.wrapping_add(cpu.esi)), cpu.ebp); }
  if cpu.zf { pc = 0x11077026; continue; }
  pc = 0x1107701d; continue;
 }
 0x1107701d => {
  { let v: u32 = 0xb0u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x11077033; continue;
 }
 0x11077026 => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xb0u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x11077033; continue;
 }
 0x11077033 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11077039); f_110dd8e0(cpu);
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x80u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  pc = 0x1107717b; continue;
 }
 0x1107707d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.eax)), 0x3ffu32); }
  if cpu.zf { pc = 0x1107714f; continue; }
  pc = 0x11077090; continue;
 }
 0x11077090 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x5cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x58u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x54u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110770b4; continue; }
  pc = 0x110770ac; continue;
 }
 0x110770ac => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x110770c5; continue; }
  pc = 0x110770b4; continue;
 }
 0x110770b4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110770c2); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110770c5; continue;
 }
 0x110770c5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax & 0x3ffu32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11197128u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  cpu.push(0x110770fa); f_11077380(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xacu32); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1107711e); f_1100ba50(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x130u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x134u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x138u32.wrapping_add(cpu.esi), v); }
  pc = 0x11077191; continue;
 }
 0x1107714f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x130u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x134u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x138u32.wrapping_add(cpu.esi), v); }
  pc = 0x1107717b; continue;
 }
 0x1107717b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x54u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x11077191; continue;
 }
 0x11077191 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x60u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x248u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110771c6); f_11076e30(cpu);
  { let v: u32 = cpu.r32(0xf0u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x110771d4; continue;
 }
 0x110771d4 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x11077226; continue; }
  pc = 0x110771d8; continue;
 }
 0x110771d8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3ffu32); }
  if cpu.zf { pc = 0x1107721d; continue; }
  pc = 0x110771e2; continue;
 }
 0x110771e2 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110771ee; continue; }
  pc = 0x110771e6; continue;
 }
 0x110771e6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x110771ff; continue; }
  pc = 0x110771ee; continue;
 }
 0x110771ee => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110771fc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110771ff; continue;
 }
 0x110771ff => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x1107721c); cpu.call(t);
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  pc = 0x1107721d; continue;
 }
 0x1107721d => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x8u32); }
  if (cpu.sf != cpu.of) { pc = 0x110771d4; continue; }
  pc = 0x11077226; continue;
 }
 0x11077226 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077230); }
 let mut pc: u32 = 0x11077230;
 loop { match pc {
 0x11077230 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.push(0x1107723e); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x11077249); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = 0x128u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0xd8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x3ffu32; cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196b10u32); cpu.push(0x11077280); cpu.call(t);
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.esi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110772b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110772b0); }
 let mut pc: u32 = 0x110772b0;
 loop { match pc {
 0x110772b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196b08u32); cpu.push(0x110772c8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110772d5; continue; }
  pc = 0x110772cf; continue;
 }
 0x110772cf => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x110772d5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110772e2); f_11077230(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110772f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110772f0); }
 let mut pc: u32 = 0x110772f0;
 loop { match pc {
 0x110772f0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11077308); f_11077230(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xb4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  pc = 0x11077335; continue;
 }
 0x11077335 => {
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xcu32); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffff4u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v = cpu.rf32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  if !cpu.zf { pc = 0x11077335; continue; }
  pc = 0x1107735f; continue;
 }
 0x1107735f => {
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xb0u32); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11077374); f_110ddbb0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077380); }
 let mut pc: u32 = 0x11077380;
 loop { match pc {
 0x11077380 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11077392); f_110772f0(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110773ae; continue; }
  pc = 0x1107739a; continue;
 }
 0x1107739a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110773ae; continue;
 }
 0x110773ae => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110773ca; continue; }
  pc = 0x110773b6; continue;
 }
 0x110773b6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110773ca; continue;
 }
 0x110773ca => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110773e6; continue; }
  pc = 0x110773d2; continue;
 }
 0x110773d2 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110773e6; continue;
 }
 0x110773e6 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11077402; continue; }
  pc = 0x110773ee; continue;
 }
 0x110773ee => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x11077402; continue;
 }
 0x11077402 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077410); }
 let mut pc: u32 = 0x11077410;
 loop { match pc {
 0x11077410 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196b08u32); cpu.push(0x11077428); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11077435; continue; }
  pc = 0x1107742f; continue;
 }
 0x1107742f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 0x11077435 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11077451); f_11077380(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077460); }
 let mut pc: u32 = 0x11077460;
 loop { match pc {
 0x11077460 => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x110774d1; continue; }
  pc = 0x1107746e; continue;
 }
 0x1107746e => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = 0x13cu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x110774ca); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 0x110774d1 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x1107752d); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077540); }
 let mut pc: u32 = 0x11077540;
 loop { match pc {
 0x11077540 => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x13cu32.wrapping_add(cpu.ecx); cpu.edx = v; }
  if !cpu.zf { pc = 0x1107755a; continue; }
  pc = 0x11077554; continue;
 }
 0x11077554 => {
  { let v: u32 = 0x8cu32.wrapping_add(cpu.ecx); cpu.edx = v; }
  pc = 0x1107755a; continue;
 }
 0x1107755a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.push(0x11077572); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077580); }
 let mut pc: u32 = 0x11077580;
 loop { match pc {
 0x11077580 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esi); cpu.edi = v; }
  cpu.push(0x11077599); f_110dd540(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110775a5); f_110dd540(cpu);
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x90u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110775b5); f_110dd540(cpu);
  { let v = cpu.st(0); cpu.wf32(0x94u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x13cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x13cu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11077628; continue; }
  pc = 0x110775f4; continue;
 }
 0x110775f4 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110775ff); f_110ddca0(cpu);
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xb0u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xb0u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107761c); f_110ddbb0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11077623); f_110dd940(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  pc = 0x11077638; continue;
 }
 0x11077628 => {
  { let v: u32 = 0xb0u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11077635); f_110ddca0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11077638; continue;
 }
 0x11077638 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x78u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x84u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x254u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1c4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1c8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1ccu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1d0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1d4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1d8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1dcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1e0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1e4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xf0u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  pc = 0x1107770f; continue;
 }
 0x1107770f => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x11077761; continue; }
  pc = 0x11077713; continue;
 }
 0x11077713 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3ffu32); }
  if cpu.zf { pc = 0x11077758; continue; }
  pc = 0x1107771d; continue;
 }
 0x1107771d => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x11077729; continue; }
  pc = 0x11077721; continue;
 }
 0x11077721 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1107773a; continue; }
  pc = 0x11077729; continue;
 }
 0x11077729 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11077737); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107773a; continue;
 }
 0x1107773a => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.push(0x11077757); cpu.call(t);
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  pc = 0x11077758; continue;
 }
 0x11077758 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x8u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107770f; continue; }
  pc = 0x11077761; continue;
 }
 0x11077761 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077770); }
 let mut pc: u32 = 0x11077770;
 loop { match pc {
 0x11077770 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x78u32); cpu.esp = v; }
  { let v: u32 = 0x1116e0bcu32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110777d8; continue; }
  pc = 0x110777b1; continue;
 }
 0x110777b1 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = 0x1116e0bcu32; cpu.push(v); }
  cpu.push(0x110777cf); f_11139d8d(cpu);
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x110777ee; continue;
 }
 0x110777d8 => {
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110777ee; continue;
 }
 0x110777ee => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = 0x11176df4u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x48u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x4cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x2cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x90u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x2b8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x64u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11077897); f_11089400(cpu);
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x6cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11077907; continue; }
  pc = 0x110778b8; continue;
 }
 0x110778b8 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11077907; continue; }
  pc = 0x110778c0; continue;
 }
 0x110778c0 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11077907; continue; }
  pc = 0x110778c8; continue;
 }
 0x110778c8 => {
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11077907; continue; }
  pc = 0x110778d3; continue;
 }
 0x110778d3 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x110778f3); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xd4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11077907 => {
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xd4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077920); }
 let mut pc: u32 = 0x11077920;
 loop { match pc {
 0x11077920 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11077965; continue; }
  pc = 0x11077935; continue;
 }
 0x11077935 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11077965; continue; }
  pc = 0x1107793c; continue;
 }
 0x1107793c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107794f; continue; }
  pc = 0x11077940; continue;
 }
 0x11077940 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107794c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107794f; continue;
 }
 0x1107794f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11077957); f_1109d800(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x1107795f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11077965 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11077971); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x11077981); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077990); }
 let mut pc: u32 = 0x11077990;
 loop { match pc {
 0x11077990 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a368u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110779c4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11077a09; continue; }
  pc = 0x110779e0; continue;
 }
 0x110779e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11077a09; continue; }
  pc = 0x110779e8; continue;
 }
 0x110779e8 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110779fd; continue; }
  pc = 0x110779ed; continue;
 }
 0x110779ed => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110779fa); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110779fd; continue;
 }
 0x110779fd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11077a05); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11077a1e; continue;
 }
 0x11077a09 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11077a16); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x11077a1e; continue;
 }
 0x11077a1e => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11077a43; continue; }
  pc = 0x11077a22; continue;
 }
 0x11077a22 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11077a2e); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x11077ae2; continue;
 }
 0x11077a43 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11077a9c; continue; }
  pc = 0x11077a4b; continue;
 }
 0x11077a4b => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x11077ae2; continue; }
  pc = 0x11077a53; continue;
 }
 0x11077a53 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11077a5c); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x11077a9c; continue; }
  pc = 0x11077a66; continue;
 }
 0x11077a66 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11077a9c; continue; }
  pc = 0x11077a6f; continue;
 }
 0x11077a6f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11077a8d; continue; }
  pc = 0x11077a7b; continue;
 }
 0x11077a7b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11077a7b; continue; }
  pc = 0x11077a8d; continue;
 }
 0x11077a8d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11077ae2; continue;
 }
 0x11077a9c => {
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
  cpu.push(0x11077ab8); f_11116d20(cpu);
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
  pc = 0x11077ae2; continue;
 }
 0x11077ae2 => {
  { let v: u32 = 0x1116e450u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11077b35; continue; }
  pc = 0x11077aeb; continue;
 }
 0x11077aeb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x11077af3; continue;
 }
 0x11077af3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x11077b17; continue; }
  pc = 0x11077afb; continue;
 }
 0x11077afb => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11077b13; continue; }
  pc = 0x11077aff; continue;
 }
 0x11077aff => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x11077b17; continue; }
  pc = 0x11077b09; continue;
 }
 0x11077b09 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11077af3; continue; }
  pc = 0x11077b13; continue;
 }
 0x11077b13 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11077b1c; continue;
 }
 0x11077b17 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11077b1c; continue;
 }
 0x11077b1c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x11077b35; continue; }
  pc = 0x11077b25; continue;
 }
 0x11077b25 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x188u32.wrapping_add(cpu.eax), v); }
  pc = 0x11077b61; continue;
 }
 0x11077b35 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11077b54); f_11088b50(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x188u32.wrapping_add(cpu.edx), v); }
  pc = 0x11077b61; continue;
 }
 0x11077b61 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11077b9e; continue; }
  pc = 0x11077b71; continue;
 }
 0x11077b71 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x11077b9e; continue; }
  pc = 0x11077b82; continue;
 }
 0x11077b82 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11077b9e; continue; }
  pc = 0x11077b86; continue;
 }
 0x11077b86 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11077b95; continue; }
  pc = 0x11077b8c; continue;
 }
 0x11077b8c => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11077b92); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11077b95; continue;
 }
 0x11077b95 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11077b9b); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11077b9e; continue;
 }
 0x11077b9e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077bc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077bc0); }
 let mut pc: u32 = 0x11077bc0;
 loop { match pc {
 0x11077bc0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a41du32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x188u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11077bf0); f_11088c30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11077f86; continue; }
  pc = 0x11077bfb; continue;
 }
 0x11077bfb => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x11077c0c; continue; }
  pc = 0x11077c08; continue;
 }
 0x11077c08 => {
  { let v: u32 = cpu.eax; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  pc = 0x11077c0c; continue;
 }
 0x11077c0c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x11077c1a; continue; }
  pc = 0x11077c18; continue;
 }
 0x11077c18 => {
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x11077c1a; continue;
 }
 0x11077c1a => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11077c21); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11077c44; continue; }
  pc = 0x11077c34; continue;
 }
 0x11077c34 => {
  { let v = 0x11195498u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11077c40); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11077c46; continue;
 }
 0x11077c44 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11077c46; continue;
 }
 0x11077c46 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x11077c91; continue; }
  pc = 0x11077c54; continue;
 }
 0x11077c54 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11077c5b); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11077c81; continue; }
  pc = 0x11077c70; continue;
 }
 0x11077c70 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11077c7d); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11077c83; continue;
 }
 0x11077c81 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11077c83; continue;
 }
 0x11077c83 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11077c91); f_11028600(cpu);
  pc = 0x11077c91; continue;
 }
 0x11077c91 => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11077c9f); f_11077fa0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077cb4); f_110287d0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077cc5); f_11001840(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077cd2); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11077d16; continue; }
  pc = 0x11077cd9; continue;
 }
 0x11077cd9 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11077ce0); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x4u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11077d06; continue; }
  pc = 0x11077cf5; continue;
 }
 0x11077cf5 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11077d02); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11077d08; continue;
 }
 0x11077d06 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11077d08; continue;
 }
 0x11077d08 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11077d16); f_11028600(cpu);
  pc = 0x11077d16; continue;
 }
 0x11077d16 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11077d20); f_1109d4a0(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x11077d35); f_110287d0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x6u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077d46); f_11001840(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077d53); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11077d97; continue; }
  pc = 0x11077d5a; continue;
 }
 0x11077d5a => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11077d61); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x7u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11077d87; continue; }
  pc = 0x11077d76; continue;
 }
 0x11077d76 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11077d83); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11077d89; continue;
 }
 0x11077d87 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11077d89; continue;
 }
 0x11077d89 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11077d97); f_11028600(cpu);
  pc = 0x11077d97; continue;
 }
 0x11077d97 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11077da5); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077dba); f_110287d0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x9u32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077dcb); f_11001840(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077dd8); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11077e1c; continue; }
  pc = 0x11077ddf; continue;
 }
 0x11077ddf => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11077de6); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xau32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11077e0c; continue; }
  pc = 0x11077dfb; continue;
 }
 0x11077dfb => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11077e08); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11077e0e; continue;
 }
 0x11077e0c => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11077e0e; continue;
 }
 0x11077e0e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11077e1c); f_11028600(cpu);
  pc = 0x11077e1c; continue;
 }
 0x11077e1c => {
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11077e2a); f_110497c0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xbu32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077e3f); f_110287d0(cpu);
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xcu32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077e50); f_11001840(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077e5d); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11077ea1; continue; }
  pc = 0x11077e64; continue;
 }
 0x11077e64 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11077e6b); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xdu32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11077e91; continue; }
  pc = 0x11077e80; continue;
 }
 0x11077e80 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11077e8d); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11077e93; continue;
 }
 0x11077e91 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11077e93; continue;
 }
 0x11077e93 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11077ea1); f_11028600(cpu);
  pc = 0x11077ea1; continue;
 }
 0x11077ea1 => {
  { let v: u32 = 0x84u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11077eb2); f_110497c0(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xeu32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x11077ec7); f_110287d0(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077ed4); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11077f18; continue; }
  pc = 0x11077edb; continue;
 }
 0x11077edb => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11077ee2); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xfu32; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11077f08; continue; }
  pc = 0x11077ef7; continue;
 }
 0x11077ef7 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11077f04); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11077f0a; continue;
 }
 0x11077f08 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11077f0a; continue;
 }
 0x11077f0a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11077f18); f_11028600(cpu);
  pc = 0x11077f18; continue;
 }
 0x11077f18 => {
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11077f29); f_110497c0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077f3e); f_110287d0(cpu);
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077f4b); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11077f5a); f_11018cc0(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11077f69); f_11018cc0(cpu);
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11077f78); f_11018cc0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11077f82); f_110a21f0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x11077f86; continue;
 }
 0x11077f86 => {
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x58u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(64);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11077fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11077fa0); }
 let mut pc: u32 = 0x11077fa0;
 loop { match pc {
 0x11077fa0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a438u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11077fc4); f_11065c60(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11077fda); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x11153254u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = 0x4u16; cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = 0x7ff7u16; cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11078020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11078020); }
 let mut pc: u32 = 0x11078020;
 loop { match pc {
 0x11078020 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a4f6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x9cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11078848; continue; }
  pc = 0x1107806d; continue;
 }
 0x1107806d => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x2u32; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x11078848; continue; }
  pc = 0x11078080; continue;
 }
 0x11078080 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x110780a9; continue; }
  pc = 0x1107808e; continue;
 }
 0x1107808e => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110780a9; continue; }
  pc = 0x11078094; continue;
 }
 0x11078094 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1107809c); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110780a3); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x110780bd; continue;
 }
 0x110780a9 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110780b6); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x110780bd; continue;
 }
 0x110780bd => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x110780df; continue; }
  pc = 0x110780c4; continue;
 }
 0x110780c4 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110780df; continue; }
  pc = 0x110780c9; continue;
 }
 0x110780c9 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110780d0); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110780d7); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  pc = 0x110780f4; continue;
 }
 0x110780df => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110780eb); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  pc = 0x110780f4; continue;
 }
 0x110780f4 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x11078116; continue; }
  pc = 0x110780fb; continue;
 }
 0x110780fb => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x11078116; continue; }
  pc = 0x11078101; continue;
 }
 0x11078101 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x11078109); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11078110); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107812a; continue;
 }
 0x11078116 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11078123); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107812a; continue;
 }
 0x1107812a => {
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.eax = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if cpu.zf { pc = 0x110783c0; continue; }
  pc = 0x11078137; continue;
 }
 0x11078137 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110783c0; continue; }
  pc = 0x11078145; continue;
 }
 0x11078145 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x110783c0; continue; }
  pc = 0x1107814e; continue;
 }
 0x1107814e => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if cpu.zf { pc = 0x110783c0; continue; }
  pc = 0x11078157; continue;
 }
 0x11078157 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if cpu.zf { pc = 0x110783c0; continue; }
  pc = 0x11078160; continue;
 }
 0x11078160 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if cpu.zf { pc = 0x110783c0; continue; }
  pc = 0x11078169; continue;
 }
 0x11078169 => {
  { let v: u32 = 0x2cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110781da); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x7cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11078235); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11078290); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110782bd); f_11008400(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x110782ee; continue; }
  pc = 0x110782ca; continue;
 }
 0x110782ca => {
  { let v = cpu.rf32(0x11153204u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110782ee; continue;
 }
 0x110782ee => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x32u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if (cpu.sf == cpu.of) { pc = 0x11078307; continue; }
  pc = 0x110782ff; continue;
 }
 0x110782ff => {
  { let v = cpu.rf32(0x11153324u32); cpu.fpush(v); }
  pc = 0x1107830b; continue;
 }
 0x11078307 => {
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  pc = 0x1107830b; continue;
 }
 0x1107830b => {
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x11154648u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x7cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1107834a); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1107838e); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x68u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x6cu32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x70u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  pc = 0x110783c0; continue;
 }
 0x110783c0 => {
  { cpu.and8(cpu.r8(0x160u32.wrapping_add(cpu.edi)), 0x8u8); }
  if !cpu.zf { pc = 0x11078848; continue; }
  pc = 0x110783cd; continue;
 }
 0x110783cd => {
  { let v: u32 = cpu.r32(0x111a53f8u32); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ecx)), cpu.esi); }
  if !cpu.zf { pc = 0x11078403; continue; }
  pc = 0x110783d8; continue;
 }
 0x110783d8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110783de); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112b6230u32; cpu.push(v); }
  cpu.push(0x110783e9); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x11078403; continue; }
  pc = 0x110783f0; continue;
 }
 0x110783f0 => {
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11154640u32); cpu.set_st(0, v); }
  cpu.push(0x110783ff); f_11139dc4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x11078403; continue;
 }
 0x11078403 => {
  { cpu.sub32(cpu.r32(0x15cu32.wrapping_add(cpu.edi)), cpu.esi); }
  if cpu.zf { pc = 0x11078580; continue; }
  pc = 0x1107840f; continue;
 }
 0x1107840f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x11078416); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112cd098u32; cpu.push(v); }
  cpu.push(0x11078421); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x11078848; continue; }
  pc = 0x1107842c; continue;
 }
 0x1107842c => {
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = 0x50u32; cpu.push(v); }
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.edi)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x154u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  cpu.push(0x11078443); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11078463; continue; }
  pc = 0x11078455; continue;
 }
 0x11078455 => {
  { let v = 0x11193de8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11078461); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11078463; continue;
 }
 0x11078463 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp | 0xffffffffu32; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebp; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110784bb; continue; }
  pc = 0x11078474; continue;
 }
 0x11078474 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x1107847b); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110784a4; continue; }
  pc = 0x11078493; continue;
 }
 0x11078493 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110784a0); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110784a6; continue;
 }
 0x110784a4 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110784a6; continue;
 }
 0x110784a6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110784b7); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x110784bb; continue;
 }
 0x110784bb => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110784c5); f_1109d4a0(cpu);
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x110784dd); f_110287d0(cpu);
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110784ed); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x154u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x11078545; continue; }
  pc = 0x110784fe; continue;
 }
 0x110784fe => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11078505); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x3u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107852e; continue; }
  pc = 0x1107851d; continue;
 }
 0x1107851d => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1107852a); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11078530; continue;
 }
 0x1107852e => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11078530; continue;
 }
 0x11078530 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11078541); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x11078545; continue;
 }
 0x11078545 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11078553); f_11077fa0(cpu);
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x1107856b); f_110287d0(cpu);
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107857b); f_11006f10(cpu);
  pc = 0x11078840; continue;
 }
 0x11078580 => {
  { let v = (cpu.r32(0x20u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x154u32.wrapping_add(cpu.edi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x110787f2; continue; }
  pc = 0x110785a9; continue;
 }
 0x110785a9 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp | 0xffffffffu32; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x110787a1; continue; }
  pc = 0x110785b8; continue;
 }
 0x110785b8 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110785bf); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = 0x5u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110785e3; continue; }
  pc = 0x110785d5; continue;
 }
 0x110785d5 => {
  { let v = 0x11194e28u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110785e1); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110785e3; continue;
 }
 0x110785e3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11078638; continue; }
  pc = 0x110785f1; continue;
 }
 0x110785f1 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110785f8); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x6u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11078621; continue; }
  pc = 0x11078610; continue;
 }
 0x11078610 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1107861d); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11078623; continue;
 }
 0x11078621 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11078623; continue;
 }
 0x11078623 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11078634); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x11078638; continue;
 }
 0x11078638 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11078642); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x7u32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107865a); f_110287d0(cpu);
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107866a); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110786b8; continue; }
  pc = 0x11078671; continue;
 }
 0x11078671 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11078678); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x8u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110786a1; continue; }
  pc = 0x11078690; continue;
 }
 0x11078690 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1107869d); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110786a3; continue;
 }
 0x110786a1 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110786a3; continue;
 }
 0x110786a3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110786b4); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x110786b8; continue;
 }
 0x110786b8 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110786c6); f_11013cd0(cpu);
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x9u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x110786de); f_110287d0(cpu);
  { let v: u32 = 0x4cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110786ee); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107873c; continue; }
  pc = 0x110786f5; continue;
 }
 0x110786f5 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110786fc); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xau32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11078725; continue; }
  pc = 0x11078714; continue;
 }
 0x11078714 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11078721); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11078727; continue;
 }
 0x11078725 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11078727; continue;
 }
 0x11078727 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11078738); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x1107873c; continue;
 }
 0x1107873c => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107874d); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xbu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11078768); f_110287d0(cpu);
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107877b); f_11006f10(cpu);
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11078784); f_11009400(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107878c); f_11018cc0(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11078795); f_11018cc0(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107879f); f_110a21f0(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110787a1; continue;
 }
 0x110787a1 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110787a8); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = 0xcu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110787cc; continue; }
  pc = 0x110787be; continue;
 }
 0x110787be => {
  { let v = 0x111954e8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110787ca); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110787cc; continue;
 }
 0x110787cc => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110787df); f_11011540(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110787eb); f_11018cc0(cpu);
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x11078839; continue;
 }
 0x110787f2 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110787f9); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = 0xdu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107881d; continue; }
  pc = 0x1107880f; continue;
 }
 0x1107880f => {
  { let v = 0x11194f68u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107881b); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107881d; continue;
 }
 0x1107881d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11078834); f_11078870(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x11078839; continue;
 }
 0x11078839 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11078840); f_11011540(cpu);
  pc = 0x11078840; continue;
 }
 0x11078840 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11078848); f_110a21f0(cpu);
  pc = 0x11078848; continue;
 }
 0x11078848 => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xa8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11078870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11078870); }
 let mut pc: u32 = 0x11078870;
 loop { match pc {
 0x11078870 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a539u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110789a5; continue; }
  pc = 0x1107889f; continue;
 }
 0x1107889f => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110788a6); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110788b9; continue; }
  pc = 0x110788ad; continue;
 }
 0x110788ad => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110788bb; continue;
 }
 0x110788b9 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110788bb; continue;
 }
 0x110788bb => {
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x11078911; continue; }
  pc = 0x110788cc; continue;
 }
 0x110788cc => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110788db); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11078902; continue; }
  pc = 0x110788ea; continue;
 }
 0x110788ea => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11078902); f_11139ec9(cpu);
  pc = 0x11078902; continue;
 }
 0x11078902 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110789a5; continue;
 }
 0x11078911 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11078923; continue; }
  pc = 0x11078920; continue;
 }
 0x11078920 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x11078923; continue;
 }
 0x11078923 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11078936); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x2u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11078963; continue; }
  pc = 0x11078949; continue;
 }
 0x11078949 => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11078961); f_11139ec9(cpu);
  pc = 0x11078965; continue;
 }
 0x11078963 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x11078965; continue;
 }
 0x11078965 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11078994; continue; }
  pc = 0x11078978; continue;
 }
 0x11078978 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1107897a; continue;
 }
 0x1107897a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x11078989); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107897a; continue; }
  pc = 0x11078994; continue;
 }
 0x11078994 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110789a1; continue; }
  pc = 0x11078998; continue;
 }
 0x11078998 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110789a1); cpu.call(t);
  pc = 0x110789a1; continue;
 }
 0x110789a1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x110789a5; continue;
 }
 0x110789a5 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110789ae); f_11065c60(cpu);
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110789c9); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11153254u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x7ff7u16; cpu.w16(0x22u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x11078a13; continue; }
  pc = 0x11078a0a; continue;
 }
 0x11078a0a => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11078a13); f_11028600(cpu);
  pc = 0x11078a13; continue;
 }
 0x11078a13 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x11078a28; continue; }
  pc = 0x11078a1d; continue;
 }
 0x11078a1d => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11078a28); f_11028600(cpu);
  pc = 0x11078a28; continue;
 }
 0x11078a28 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x11078a3d); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x11078a70; continue; }
  pc = 0x11078a50; continue;
 }
 0x11078a50 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.edi); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x11078a6c; continue; }
  pc = 0x11078a61; continue;
 }
 0x11078a61 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x11078a6c; continue; }
  pc = 0x11078a65; continue;
 }
 0x11078a65 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11078a6c); f_11007780(cpu);
  pc = 0x11078a6c; continue;
 }
 0x11078a6c => {
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x11078a70; continue;
 }
 0x11078a70 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11078a81); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x38u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11078aa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11078aa0); }
 let mut pc: u32 = 0x11078aa0;
 loop { match pc {
 0x11078aa0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a59cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11078ac6); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11078aeb; continue; }
  pc = 0x11078ad7; continue;
 }
 0x11078ad7 => {
  { let v = 0x11194298u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11078ae3); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x11078af1; continue;
 }
 0x11078aeb => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.ebp = v; }
  pc = 0x11078af1; continue;
 }
 0x11078af1 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x11078c0b; continue; }
  pc = 0x11078b04; continue;
 }
 0x11078b04 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11078b0b); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x11078b1e; continue; }
  pc = 0x11078b12; continue;
 }
 0x11078b12 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11078b20; continue;
 }
 0x11078b1e => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11078b20; continue;
 }
 0x11078b20 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x11078b7a; continue; }
  pc = 0x11078b34; continue;
 }
 0x11078b34 => {
  { let v = 0x28u32; cpu.push(v); }
  cpu.push(0x11078b3b); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = 0x2u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11078b6b; continue; }
  pc = 0x11078b4e; continue;
 }
 0x11078b4e => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11078b6b); f_11139ec9(cpu);
  pc = 0x11078b6b; continue;
 }
 0x11078b6b => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11078c09; continue;
 }
 0x11078b7a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11078b85; continue; }
  pc = 0x11078b82; continue;
 }
 0x11078b82 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x11078b85; continue;
 }
 0x11078b85 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11078b98); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x3u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11078bc7; continue; }
  pc = 0x11078bab; continue;
 }
 0x11078bab => {
  { let v = 0x11006f10u32; cpu.push(v); }
  { let v = 0x1100d6a0u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x24u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11078bc3); f_11139ec9(cpu);
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  pc = 0x11078bc9; continue;
 }
 0x11078bc7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11078bc9; continue;
 }
 0x11078bc9 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11078bf8; continue; }
  pc = 0x11078bdc; continue;
 }
 0x11078bdc => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11078bde; continue;
 }
 0x11078bde => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  cpu.push(0x11078bed); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11078bde; continue; }
  pc = 0x11078bf8; continue;
 }
 0x11078bf8 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11078c05; continue; }
  pc = 0x11078bfc; continue;
 }
 0x11078bfc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x11078c05); cpu.call(t);
  pc = 0x11078c05; continue;
 }
 0x11078c05 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x11078c09; continue;
 }
 0x11078c09 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11078c0b; continue;
 }
 0x11078c0b => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11078c14); f_11065c60(cpu);
  { let v: u32 = 0x4u32; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11078c2e); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x48u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11078c45); f_11008330(cpu);
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x11153254u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = 0x7ff7u16; cpu.w16(0x26u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x6u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x11078c7a; continue; }
  pc = 0x11078c71; continue;
 }
 0x11078c71 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11078c7a); f_11028600(cpu);
  pc = 0x11078c7a; continue;
 }
 0x11078c7a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x11078c8f; continue; }
  pc = 0x11078c84; continue;
 }
 0x11078c84 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11078c8f); f_11028600(cpu);
  pc = 0x11078c8f; continue;
 }
 0x11078c8f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x11078ca4); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x7u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11078cb8); f_11001840(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11078cc9); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x11078cd3); f_110a21f0(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x3cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11078cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11078cf0); }
 let mut pc: u32 = 0x11078cf0;
 loop { match pc {
 0x11078cf0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xa0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x11078d21; continue; }
  pc = 0x11078d1d; continue;
 }
 0x11078d1d => {
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x11078d21; continue;
 }
 0x11078d21 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x11176e58u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v = 0x6180001u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11196e48u32; cpu.push(v); }
  { let v = 0x11196e48u32; cpu.push(v); }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11078d5c); f_11089400(cpu);
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11079046; continue; }
  pc = 0x11078d81; continue;
 }
 0x11078d81 => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x11079046; continue; }
  pc = 0x11078d95; continue;
 }
 0x11078d95 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v = 0x11176e44u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x6180001u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x11154650u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11154650u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x84u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11196e48u32; cpu.push(v); }
  { let v = 0x11196e48u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11078e07); f_11089400(cpu);
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11079046; continue; }
  pc = 0x11078e2c; continue;
 }
 0x11078e2c => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x11079046; continue; }
  pc = 0x11078e40; continue;
 }
 0x11078e40 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v = 0x11176e30u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x6180001u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.st(0) - cpu.rf32(0x11154650u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11154650u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x84u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11196960u32; cpu.push(v); }
  { let v = 0x11196960u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11078eb2); f_11089400(cpu);
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11079046; continue; }
  pc = 0x11078ed7; continue;
 }
 0x11078ed7 => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x11079046; continue; }
  pc = 0x11078eeb; continue;
 }
 0x11078eeb => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v = 0x11176e1cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x6180001u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.st(0) + cpu.rf32(0x11154650u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11154650u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x84u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11196960u32; cpu.push(v); }
  { let v = 0x11196960u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11078f5d); f_11089400(cpu);
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11079046; continue; }
  pc = 0x11078f82; continue;
 }
 0x11078f82 => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x11079046; continue; }
  pc = 0x11078f96; continue;
 }
 0x11078f96 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11154650u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11154650u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x11176e08u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x6180001u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = 0x11196960u32; cpu.push(v); }
  { let v = 0x11196960u32; cpu.push(v); }
  { let v: u32 = 0x90u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11079006); f_11089400(cpu);
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11079046; continue; }
  pc = 0x11079027; continue;
 }
 0x11079027 => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x11079046; continue; }
  pc = 0x11079037; continue;
 }
 0x11079037 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa0u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x11079046 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa0u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11079060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079060); }
 let mut pc: u32 = 0x11079060;
 loop { match pc {
 0x11079060 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110790b4; continue; }
  pc = 0x11079071; continue;
 }
 0x11079071 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110790b4; continue; }
  pc = 0x11079079; continue;
 }
 0x11079079 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x110790a4; continue; }
  pc = 0x1107907e; continue;
 }
 0x1107907e => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x11079093; continue; }
  pc = 0x11079083; continue;
 }
 0x11079083 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11079090); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11079093; continue;
 }
 0x11079093 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107909e); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110790bc; continue;
 }
 0x110790a4 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110790b1); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110790b4; continue;
 }
 0x110790b4 => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x110790bc; continue;
 }
 0x110790bc => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11079119; continue; }
  pc = 0x110790c3; continue;
 }
 0x110790c3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11079119; continue; }
  pc = 0x110790ca; continue;
 }
 0x110790ca => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11079101; continue; }
  pc = 0x110790cf; continue;
 }
 0x110790cf => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110790e4; continue; }
  pc = 0x110790d4; continue;
 }
 0x110790d4 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110790e1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110790e4; continue;
 }
 0x110790e4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110790ec); f_1109db90(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1107911f; continue; }
  pc = 0x110790f9; continue;
 }
 0x110790f9 => {
  { let v = cpu.rf32(0x111a8218u32) / cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1107911f; continue;
 }
 0x11079101 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107910e); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107911f; continue;
 }
 0x11079119 => {
  { let v = cpu.rf32(0x11154654u32); cpu.fpush(v); }
  pc = 0x1107911f; continue;
 }
 0x1107911f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.rf32(0x1a8u32.wrapping_add(cpu.eax)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107913f; continue; }
  pc = 0x11079137; continue;
 }
 0x11079137 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107913f; continue;
 }
 0x1107913f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107914b); f_11076860(cpu);
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1107916a; continue; }
  pc = 0x1107915a; continue;
 }
 0x1107915a => {
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107916a); f_11012640(cpu);
  pc = 0x1107916a; continue;
 }
 0x1107916a => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107918c); f_1108b090(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110791a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110791a0); }
 let mut pc: u32 = 0x110791a0;
 loop { match pc {
 0x110791a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11154654u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1a8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11154654u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110791e2; continue; }
  pc = 0x110791da; continue;
 }
 0x110791da => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  pc = 0x110791e2; continue;
 }
 0x110791e2 => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110791fb; continue; }
  pc = 0x110791f3; continue;
 }
 0x110791f3 => {
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x110791fb; continue;
 }
 0x110791fb => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x11079228; continue; }
  pc = 0x1107920c; continue;
 }
 0x1107920c => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x11079228; continue; }
  pc = 0x1107921d; continue;
 }
 0x1107921d => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  pc = 0x11079235; continue;
 }
 0x11079228 => {
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x11079235; continue;
 }
 0x11079235 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107923c); f_11012640(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11079248); f_1106b1e0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11079254); f_11076860(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11079260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079260); }
 let mut pc: u32 = 0x11079260;
 loop { match pc {
 0x11079260 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110792be; continue; }
  pc = 0x11079271; continue;
 }
 0x11079271 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110792be; continue; }
  pc = 0x11079279; continue;
 }
 0x11079279 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x110792a4; continue; }
  pc = 0x1107927e; continue;
 }
 0x1107927e => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x11079293; continue; }
  pc = 0x11079283; continue;
 }
 0x11079283 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11079290); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11079293; continue;
 }
 0x11079293 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107929e); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110792c6; continue;
 }
 0x110792a4 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110792b1); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110792c6; continue;
 }
 0x110792be => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110792c6; continue;
 }
 0x110792c6 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11079323; continue; }
  pc = 0x110792cd; continue;
 }
 0x110792cd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11079323; continue; }
  pc = 0x110792d4; continue;
 }
 0x110792d4 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107930b; continue; }
  pc = 0x110792d9; continue;
 }
 0x110792d9 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110792ee; continue; }
  pc = 0x110792de; continue;
 }
 0x110792de => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110792eb); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110792ee; continue;
 }
 0x110792ee => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110792f6); f_1109db90(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11079329; continue; }
  pc = 0x11079303; continue;
 }
 0x11079303 => {
  { let v = cpu.rf32(0x111a8218u32) / cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11079329; continue;
 }
 0x1107930b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11079318); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11079329; continue;
 }
 0x11079323 => {
  { let v = cpu.rf32(0x11154654u32); cpu.fpush(v); }
  pc = 0x11079329; continue;
 }
 0x11079329 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.rf32(0x1a8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11079362; continue; }
  pc = 0x11079349; continue;
 }
 0x11079349 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107935b); f_11076860(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11079362 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11079382; continue; }
  pc = 0x11079371; continue;
 }
 0x11079371 => {
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11079382); f_11012640(cpu);
  pc = 0x11079382; continue;
 }
 0x11079382 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107938e); f_11076860(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110793a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110793a0); }
 let mut pc: u32 = 0x110793a0;
 loop { match pc {
 0x110793a0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110793f4; continue; }
  pc = 0x110793b1; continue;
 }
 0x110793b1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110793f4; continue; }
  pc = 0x110793b9; continue;
 }
 0x110793b9 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x110793e4; continue; }
  pc = 0x110793be; continue;
 }
 0x110793be => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x110793d3; continue; }
  pc = 0x110793c3; continue;
 }
 0x110793c3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110793d0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110793d3; continue;
 }
 0x110793d3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x110793de); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110793fc; continue;
 }
 0x110793e4 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110793f1); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110793f4; continue;
 }
 0x110793f4 => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x110793fc; continue;
 }
 0x110793fc => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11079459; continue; }
  pc = 0x11079403; continue;
 }
 0x11079403 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11079459; continue; }
  pc = 0x1107940a; continue;
 }
 0x1107940a => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11079441; continue; }
  pc = 0x1107940f; continue;
 }
 0x1107940f => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x11079424; continue; }
  pc = 0x11079414; continue;
 }
 0x11079414 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11079421); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11079424; continue;
 }
 0x11079424 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107942c); f_1109db90(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1107945f; continue; }
  pc = 0x11079439; continue;
 }
 0x11079439 => {
  { let v = cpu.rf32(0x111a8218u32) / cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1107945f; continue;
 }
 0x11079441 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107944e); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107945f; continue;
 }
 0x11079459 => {
  { let v = cpu.rf32(0x11154654u32); cpu.fpush(v); }
  pc = 0x1107945f; continue;
 }
 0x1107945f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.rf32(0x1a8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x11079498; continue; }
  pc = 0x11079481; continue;
 }
 0x11079481 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x11079491); f_11012640(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11079498 => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110794b1; continue; }
  pc = 0x110794a7; continue;
 }
 0x110794a7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110794d1; continue;
 }
 0x110794b1 => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110794d1; continue; }
  pc = 0x110794c0; continue;
 }
 0x110794c0 => {
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110794d1); f_11012640(cpu);
  pc = 0x110794d1; continue;
 }
 0x110794d1 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110794dd); f_11076860(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110794ff); f_1108b090(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11079510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079510); }
 let mut pc: u32 = 0x11079510;
 loop { match pc {
 0x11079510 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11079558; continue; }
  pc = 0x11079525; continue;
 }
 0x11079525 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11079558; continue; }
  pc = 0x1107952c; continue;
 }
 0x1107952c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107953f; continue; }
  pc = 0x11079530; continue;
 }
 0x11079530 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107953c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107953f; continue;
 }
 0x1107953f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11079547); f_1109db90(cpu);
  cpu.push(0x1107954c); f_11139dc4(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x11079558 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11079564); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.push(0x11079572); f_11139dc4(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11079580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079580); }
 let mut pc: u32 = 0x11079580;
 loop { match pc {
 0x11079580 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x54u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x160u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.and8((cpu.eax as u8), 0x3u8); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110796c1; continue; }
  pc = 0x110795ae; continue;
 }
 0x110795ae => {
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153310u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110795cf; continue; }
  pc = 0x110795be; continue;
 }
 0x110795be => {
  { let v: u32 = 0x0u32; cpu.w32(0xd4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x54u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110795cf => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = 0x11176e6cu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf64(0x11153d98u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x2b8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11079633); f_11089400(cpu);
  { let v: u32 = 0xfu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.movs(4, true); }
  { let v = cpu.rf32(0x44u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153378u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  if cpu.zf { pc = 0x11079669; continue; }
  pc = 0x11079658; continue;
 }
 0x11079658 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11079669; continue; }
  pc = 0x1107965c; continue;
 }
 0x1107965c => {
  { let v: u32 = cpu.eax; cpu.w32(0xd4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x54u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11079669 => {
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xd4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0xd8u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.w32(0xecu32.wrapping_add(cpu.ebx), v); }
  if !cpu.zf { pc = 0x110796c1; continue; }
  pc = 0x11079692; continue;
 }
 0x11079692 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110796c1; continue; }
  pc = 0x1107969a; continue;
 }
 0x1107969a => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x110796ba); cpu.call(t);
  { let v: u32 = 0x0u32; cpu.w32(0x70u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110796c1; continue;
 }
 0x110796c1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x54u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110796d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110796d0); }
 let mut pc: u32 = 0x110796d0;
 loop { match pc {
 0x110796d0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.edi); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107972b; continue; }
  pc = 0x110796de; continue;
 }
 0x110796de => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107972b; continue; }
  pc = 0x110796e5; continue;
 }
 0x110796e5 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110796ec); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110796fd; continue; }
  pc = 0x110796f2; continue;
 }
 0x110796f2 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110796fd; continue; }
  pc = 0x110796f9; continue;
 }
 0x110796f9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x11079702; continue;
 }
 0x110796fd => {
  { let v: u32 = 0x1118fd20u32; cpu.eax = v; }
  pc = 0x11079702; continue;
 }
 0x11079702 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x2au8); }
  if cpu.zf { pc = 0x1107971d; continue; }
  pc = 0x11079707; continue;
 }
 0x11079707 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x11176decu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11079716); f_1113a1d0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107972b; continue; }
  pc = 0x1107971d; continue;
 }
 0x1107971d => {
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11079726); f_110768b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107972b => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x11079734); f_110768b0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11079740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079740); }
 let mut pc: u32 = 0x11079740;
 loop { match pc {
 0x11079740 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11079747); f_110768b0(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11079750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079750); }
 let mut pc: u32 = 0x11079750;
 loop { match pc {
 0x11079750 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1107975a); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0xfeu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x1f8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11079770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079770); }
 let mut pc: u32 = 0x11079770;
 loop { match pc {
 0x11079770 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a5c0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110797a3); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xbf800000u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xbf800000u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110797d1); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110797f2; continue; }
  pc = 0x110797ea; continue;
 }
 0x110797ea => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x11079826; continue; }
  pc = 0x110797f2; continue;
 }
 0x110797f2 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x11079808; continue; }
  pc = 0x110797ff; continue;
 }
 0x110797ff => {
  cpu.push(0x11079804); f_11006d80(cpu);
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x11079808; continue;
 }
 0x11079808 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x11079a42; continue; }
  pc = 0x1107981c; continue;
 }
 0x1107981c => {
  cpu.push(0x11079821); f_11006d80(cpu);
  pc = 0x11079a42; continue;
 }
 0x11079826 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1107982e); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11079835); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if !cpu.zf { pc = 0x1107985c; continue; }
  pc = 0x1107983b; continue;
 }
 0x1107983b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11079847); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11079948; continue;
 }
 0x1107985c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x110798af; continue; }
  pc = 0x11079864; continue;
 }
 0x11079864 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11079880); f_11116d20(cpu);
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
  pc = 0x11079946; continue;
 }
 0x110798af => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x11079948; continue; }
  pc = 0x110798b7; continue;
 }
 0x110798b7 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110798c0); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x11079900; continue; }
  pc = 0x110798ca; continue;
 }
 0x110798ca => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11079900; continue; }
  pc = 0x110798d3; continue;
 }
 0x110798d3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110798f1; continue; }
  pc = 0x110798df; continue;
 }
 0x110798df => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110798df; continue; }
  pc = 0x110798f1; continue;
 }
 0x110798f1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11079948; continue;
 }
 0x11079900 => {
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
  cpu.push(0x1107991c); f_11116d20(cpu);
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
  pc = 0x11079946; continue;
 }
 0x11079946 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x11079948; continue;
 }
 0x11079948 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x11079989; continue; }
  pc = 0x1107994f; continue;
 }
 0x1107994f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11079989; continue; }
  pc = 0x11079957; continue;
 }
 0x11079957 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x11079971; continue; }
  pc = 0x1107995c; continue;
 }
 0x1107995c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x11079964); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107996b); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11079989; continue;
 }
 0x11079971 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107997e); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x11079989; continue;
 }
 0x11079989 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110799fa; continue; }
  pc = 0x11079990; continue;
 }
 0x11079990 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110799fa; continue; }
  pc = 0x11079998; continue;
 }
 0x11079998 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x110799ae; continue; }
  pc = 0x1107999d; continue;
 }
 0x1107999d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x110799a5); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110799ac); f_1109d800(cpu);
  pc = 0x110799c3; continue;
 }
 0x110799ae => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110799bb); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x110799c3; continue;
 }
 0x110799c3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110799cd); f_110022a0(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0x11176e80u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110799dc); f_11045ec0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x110799ed; continue; }
  pc = 0x110799e3; continue;
 }
 0x110799e3 => {
  { let v: u32 = 0x461c4000u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x110799fa; continue;
 }
 0x110799ed => {
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110799f6); f_11009460(cpu);
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110799fa; continue;
 }
 0x110799fa => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11079a0d); f_11001fa0(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11079a1a); f_11001900(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x11079a23); f_11079a60(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11079a31); f_11001840(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11079a42); f_11001840(cpu);
  pc = 0x11079a42; continue;
 }
 0x11079a42 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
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
pub fn f_11079a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079a60); }
 let mut pc: u32 = 0x11079a60;
 loop { match pc {
 0x11079a60 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a5e8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11079a99); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x11079c7a; continue; }
  pc = 0x11079ab2; continue;
 }
 0x11079ab2 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11079c7a; continue; }
  pc = 0x11079abb; continue;
 }
 0x11079abb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196b40u32); cpu.push(0x11079ac5); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x11079c4d; continue; }
  pc = 0x11079ad0; continue;
 }
 0x11079ad0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11079aec); f_11025d80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x11079b19; continue; }
  pc = 0x11079af9; continue;
 }
 0x11079af9 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11079b05); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11079c0a; continue;
 }
 0x11079b19 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x11079b6c; continue; }
  pc = 0x11079b21; continue;
 }
 0x11079b21 => {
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
  cpu.push(0x11079b3d); f_11116d20(cpu);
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
  pc = 0x11079c02; continue;
 }
 0x11079b6c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x11079c0a; continue; }
  pc = 0x11079b74; continue;
 }
 0x11079b74 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11079b7d); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x11079bbc; continue; }
  pc = 0x11079b87; continue;
 }
 0x11079b87 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11079bbc; continue; }
  pc = 0x11079b90; continue;
 }
 0x11079b90 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x11079bae; continue; }
  pc = 0x11079b9c; continue;
 }
 0x11079b9c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x11079b9c; continue; }
  pc = 0x11079bae; continue;
 }
 0x11079bae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11079c06; continue;
 }
 0x11079bbc => {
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
  cpu.push(0x11079bd8); f_11116d20(cpu);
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
  pc = 0x11079c02; continue;
 }
 0x11079c02 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x11079c06; continue;
 }
 0x11079c06 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x11079c0a; continue;
 }
 0x11079c0a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11079c37; continue; }
  pc = 0x11079c17; continue;
 }
 0x11079c17 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x11079c33; continue; }
  pc = 0x11079c28; continue;
 }
 0x11079c28 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11079c33; continue; }
  pc = 0x11079c2c; continue;
 }
 0x11079c2c => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11079c33); f_11007780(cpu);
  pc = 0x11079c33; continue;
 }
 0x11079c33 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x11079c37; continue;
 }
 0x11079c37 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11079c4a; continue; }
  pc = 0x11079c3f; continue;
 }
 0x11079c3f => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11079c4a; continue; }
  pc = 0x11079c44; continue;
 }
 0x11079c44 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x11079c4d; continue; }
  pc = 0x11079c4a; continue;
 }
 0x11079c4a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11079c4d; continue;
 }
 0x11079c4d => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196a94u32); cpu.push(0x11079c54); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x94u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x98u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x9cu32.wrapping_add(cpu.ecx), v); }
  pc = 0x11079c7a; continue;
 }
 0x11079c7a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11079cb7; continue; }
  pc = 0x11079c86; continue;
 }
 0x11079c86 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x11079cb3; continue; }
  pc = 0x11079c97; continue;
 }
 0x11079c97 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x11079cb3; continue; }
  pc = 0x11079c9b; continue;
 }
 0x11079c9b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11079caa; continue; }
  pc = 0x11079ca1; continue;
 }
 0x11079ca1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11079ca7); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11079caa; continue;
 }
 0x11079caa => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11079cb0); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11079cb3; continue;
 }
 0x11079cb3 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11079cb7; continue;
 }
 0x11079cb7 => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11079ce5; continue; }
  pc = 0x11079cc3; continue;
 }
 0x11079cc3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.sf { pc = 0x11079ce5; continue; }
  pc = 0x11079ccc; continue;
 }
 0x11079ccc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11079cdc; continue; }
  pc = 0x11079cd3; continue;
 }
 0x11079cd3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11079cd9); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11079cdc; continue;
 }
 0x11079cdc => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x11079ce2); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x11079ce5; continue;
 }
 0x11079ce5 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11079d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079d00); }
 let mut pc: u32 = 0x11079d00;
 loop { match pc {
 0x11079d00 => {
  cpu.push(0x11079d05); f_11079d10(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11079d10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079d10); }
 let mut pc: u32 = 0x11079d10;
 loop { match pc {
 0x11079d10 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x94u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11079d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11079d20); }
 let mut pc: u32 = 0x11079d20;
 loop { match pc {
 0x11079d20 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a610u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11079d53); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11079d71); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xbf800000u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xbf800000u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x5u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = 0x24u32; cpu.ebp = v; }
  pc = 0x11079da1; continue;
 }
 0x11079da1 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11079db4; continue; }
  pc = 0x11079db0; continue;
 }
 0x11079db0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11079db7; continue;
 }
 0x11079db4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x11079db7; continue;
 }
 0x11079db7 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1107a09c; continue; }
  pc = 0x11079dbf; continue;
 }
 0x11079dbf => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1107a093; continue; }
  pc = 0x11079dcb; continue;
 }
 0x11079dcb => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.edx = v; }
  pc = cpu.r32(0x1107a0fcu32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11079dd5 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11079e0d; continue; }
  pc = 0x11079dd9; continue;
 }
 0x11079dd9 => {
  { cpu.sub32(cpu.ebp, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x11079e0d; continue; }
  pc = 0x11079dde; continue;
 }
 0x11079dde => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x11079e0d; continue; }
  pc = 0x11079de5; continue;
 }
 0x11079de5 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11079ded; continue; }
  pc = 0x11079de9; continue;
 }
 0x11079de9 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11079dfd; continue; }
  pc = 0x11079ded; continue;
 }
 0x11079ded => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x11079dfa); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11079dfd; continue;
 }
 0x11079dfd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x11079e09); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11079e21; continue;
 }
 0x11079e0d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11079e19); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x11079e21; continue;
 }
 0x11079e21 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11079e4a; continue; }
  pc = 0x11079e25; continue;
 }
 0x11079e25 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11079e31); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x11079da1; continue;
 }
 0x11079e4a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11079ea3; continue; }
  pc = 0x11079e52; continue;
 }
 0x11079e52 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11079e6c); f_11116d20(cpu);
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
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  pc = 0x11079da1; continue;
 }
 0x11079ea3 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1107a093; continue; }
  pc = 0x11079eab; continue;
 }
 0x11079eab => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11079eb4); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x11079f00; continue; }
  pc = 0x11079ebe; continue;
 }
 0x11079ebe => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11079f00; continue; }
  pc = 0x11079ec7; continue;
 }
 0x11079ec7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11079ee5; continue; }
  pc = 0x11079ed3; continue;
 }
 0x11079ed3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11079ed3; continue; }
  pc = 0x11079ee5; continue;
 }
 0x11079ee5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  pc = 0x11079da1; continue;
 }
 0x11079f00 => {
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
  cpu.push(0x11079f1c); f_11116d20(cpu);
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
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  pc = 0x11079da1; continue;
 }
 0x11079f53 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11079f7e; continue; }
  pc = 0x11079f57; continue;
 }
 0x11079f57 => {
  { cpu.sub32(cpu.ebp, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x11079f7e; continue; }
  pc = 0x11079f5c; continue;
 }
 0x11079f5c => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x11079f7e; continue; }
  pc = 0x11079f61; continue;
 }
 0x11079f61 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11079f6a); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11079f71); f_1109daa0(cpu);
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  pc = 0x11079da1; continue;
 }
 0x11079f7e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11079f8a); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  pc = 0x11079da1; continue;
 }
 0x11079f9e => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11079fc9; continue; }
  pc = 0x11079fa2; continue;
 }
 0x11079fa2 => {
  { cpu.sub32(cpu.ebp, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x11079fc9; continue; }
  pc = 0x11079fa7; continue;
 }
 0x11079fa7 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x11079fc9; continue; }
  pc = 0x11079fac; continue;
 }
 0x11079fac => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11079fb5); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11079fbc); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  pc = 0x11079da1; continue;
 }
 0x11079fc9 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11079fd5); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  pc = 0x11079da1; continue;
 }
 0x11079fe9 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a009; continue; }
  pc = 0x11079fed; continue;
 }
 0x11079fed => {
  { cpu.sub32(cpu.ebp, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107a009; continue; }
  pc = 0x11079ff2; continue;
 }
 0x11079ff2 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x1107a009; continue; }
  pc = 0x11079ff7; continue;
 }
 0x11079ff7 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107a000); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107a007); f_1109d800(cpu);
  pc = 0x1107a01d; continue;
 }
 0x1107a009 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a015); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x1107a01d; continue;
 }
 0x1107a01d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107a027); f_110022a0(cpu);
  { let v: u32 = 0x11176e80u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107a087; continue; }
  pc = 0x1107a030; continue;
 }
 0x1107a030 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x1107a038; continue;
 }
 0x1107a038 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1107a05c; continue; }
  pc = 0x1107a040; continue;
 }
 0x1107a040 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1107a058; continue; }
  pc = 0x1107a044; continue;
 }
 0x1107a044 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1107a05c; continue; }
  pc = 0x1107a04e; continue;
 }
 0x1107a04e => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107a038; continue; }
  pc = 0x1107a058; continue;
 }
 0x1107a058 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107a061; continue;
 }
 0x1107a05c => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1107a061; continue;
 }
 0x1107a061 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1107a07f; continue; }
  pc = 0x1107a06a; continue;
 }
 0x1107a06a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = 0x461c4000u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  pc = 0x11079da1; continue;
 }
 0x1107a07f => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x1107a087; continue;
 }
 0x1107a087 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1107a08f); f_11009460(cpu);
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1107a093; continue;
 }
 0x1107a093 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  pc = 0x11079da1; continue;
 }
 0x1107a09c => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107a0be); f_110019e0(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  let t = cpu.r32(0x54u32.wrapping_add(cpu.edx)); cpu.push(0x1107a0c7); cpu.call(t);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107a0d5); f_11001840(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107a0e6); f_11001840(cpu);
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
pub fn f_1107a0fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a0fc); }
 let mut pc: u32 = 0x1107a0fc;
 loop { match pc {
 0x1107a0fc => {
  cpu.unimplemented(0x1107a0fc, "Aad");
  { cpu.pop(); }
  { let v: u32 = cpu.adc32(cpu.r32(0xffffff9fu32.wrapping_add(cpu.ebx)), cpu.edx); cpu.w32(0xffffff9fu32.wrapping_add(cpu.ebx), v); }
  { cpu.pop(); }
  { let v: u32 = cpu.adc32(cpu.r32(0xe911079fu32.wrapping_add(cpu.esi)), cpu.ebx); cpu.w32(0xe911079fu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.flags() & 0xff; cpu.eax = (cpu.eax & 0xffff00ff) | (v << 8); }
  { cpu.pop(); }
  { let v: u32 = cpu.adc32(cpu.r32(0x53909090u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x53909090u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a128; continue; }
  pc = 0x1107a120; continue;
 }
 0x1107a120 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107a137; continue; }
  pc = 0x1107a128; continue;
 }
 0x1107a128 => {
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107a131); f_1107a170(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107a137 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107a14d; continue; }
  pc = 0x1107a13d; continue;
 }
 0x1107a13d => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a14a); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107a14d; continue;
 }
 0x1107a14d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a155); f_1109daa0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107a15d); f_1107a170(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a110); }
 let mut pc: u32 = 0x1107a110;
 loop { match pc {
 0x1107a110 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a128; continue; }
  pc = 0x1107a120; continue;
 }
 0x1107a120 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107a137; continue; }
  pc = 0x1107a128; continue;
 }
 0x1107a128 => {
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107a131); f_1107a170(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107a137 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107a14d; continue; }
  pc = 0x1107a13d; continue;
 }
 0x1107a13d => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a14a); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107a14d; continue;
 }
 0x1107a14d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a155); f_1109daa0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107a15d); f_1107a170(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a170); }
 let mut pc: u32 = 0x1107a170;
 loop { match pc {
 0x1107a170 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196b58u32); cpu.push(0x1107a17f); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a190); }
 let mut pc: u32 = 0x1107a190;
 loop { match pc {
 0x1107a190 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a21b; continue; }
  pc = 0x1107a1a3; continue;
 }
 0x1107a1a3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1107a1f0; continue; }
  pc = 0x1107a1ab; continue;
 }
 0x1107a1ab => {
  { cpu.sub32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a1be; continue; }
  pc = 0x1107a1af; continue;
 }
 0x1107a1af => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a1bb); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a1be; continue;
 }
 0x1107a1be => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107a1cb); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107a31e; continue;
 }
 0x1107a1f0 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a21b; continue; }
  pc = 0x1107a1f4; continue;
 }
 0x1107a1f4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107a21b; continue; }
  pc = 0x1107a1fc; continue;
 }
 0x1107a1fc => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107a211; continue; }
  pc = 0x1107a201; continue;
 }
 0x1107a201 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a20e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a211; continue;
 }
 0x1107a211 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a219); f_1109db90(cpu);
  pc = 0x1107a231; continue;
 }
 0x1107a21b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a228); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107a231; continue;
 }
 0x1107a231 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a269; continue; }
  pc = 0x1107a241; continue;
 }
 0x1107a241 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a269; continue; }
  pc = 0x1107a248; continue;
 }
 0x1107a248 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a25c; continue; }
  pc = 0x1107a24c; continue;
 }
 0x1107a24c => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a259); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a25c; continue;
 }
 0x1107a25c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107a267); f_1109db90(cpu);
  pc = 0x1107a27e; continue;
 }
 0x1107a269 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a275); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107a27e; continue;
 }
 0x1107a27e => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a2b6; continue; }
  pc = 0x1107a28e; continue;
 }
 0x1107a28e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a2b6; continue; }
  pc = 0x1107a295; continue;
 }
 0x1107a295 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a2a9; continue; }
  pc = 0x1107a299; continue;
 }
 0x1107a299 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a2a6); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a2a9; continue;
 }
 0x1107a2a9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x1107a2b4); f_1109db90(cpu);
  pc = 0x1107a2cb; continue;
 }
 0x1107a2b6 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a2c2); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107a2cb; continue;
 }
 0x1107a2cb => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a303; continue; }
  pc = 0x1107a2db; continue;
 }
 0x1107a2db => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a303; continue; }
  pc = 0x1107a2e2; continue;
 }
 0x1107a2e2 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a2f6; continue; }
  pc = 0x1107a2e6; continue;
 }
 0x1107a2e6 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a2f3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a2f6; continue;
 }
 0x1107a2f6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x6cu32); cpu.ecx = v; }
  cpu.push(0x1107a301); f_1109db90(cpu);
  pc = 0x1107a318; continue;
 }
 0x1107a303 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a30f); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107a318; continue;
 }
 0x1107a318 => {
  { let v = cpu.st(0); cpu.wf32(0x118u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1107a31e; continue;
 }
 0x1107a31e => {
  { let v: u32 = 0x118u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(0x90u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107a345); f_1108b090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a360(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a360); }
 let mut pc: u32 = 0x1107a360;
 loop { match pc {
 0x1107a360 => {
  { let v: u32 = 0x118u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107a37e); f_1108b090(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a390(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a390); }
 let mut pc: u32 = 0x1107a390;
 loop { match pc {
 0x1107a390 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107a3b5); f_1108b090(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a3c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a3c0); }
 let mut pc: u32 = 0x1107a3c0;
 loop { match pc {
 0x1107a3c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a3f9; continue; }
  pc = 0x1107a3d5; continue;
 }
 0x1107a3d5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a3f9; continue; }
  pc = 0x1107a3dc; continue;
 }
 0x1107a3dc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a3ef; continue; }
  pc = 0x1107a3e0; continue;
 }
 0x1107a3e0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a3ec); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a3ef; continue;
 }
 0x1107a3ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a3f7); f_1109db90(cpu);
  pc = 0x1107a40e; continue;
 }
 0x1107a3f9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a405); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107a40e; continue;
 }
 0x1107a40e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107a42e); f_1108b090(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a440); }
 let mut pc: u32 = 0x1107a440;
 loop { match pc {
 0x1107a440 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a479; continue; }
  pc = 0x1107a455; continue;
 }
 0x1107a455 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a479; continue; }
  pc = 0x1107a45c; continue;
 }
 0x1107a45c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a46f; continue; }
  pc = 0x1107a460; continue;
 }
 0x1107a460 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a46c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a46f; continue;
 }
 0x1107a46f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a477); f_1109db90(cpu);
  pc = 0x1107a48e; continue;
 }
 0x1107a479 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a485); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107a48e; continue;
 }
 0x1107a48e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107a4ae); f_1108b090(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a4c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a4c0); }
 let mut pc: u32 = 0x1107a4c0;
 loop { match pc {
 0x1107a4c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a4f9; continue; }
  pc = 0x1107a4d5; continue;
 }
 0x1107a4d5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a4f9; continue; }
  pc = 0x1107a4dc; continue;
 }
 0x1107a4dc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a4ef; continue; }
  pc = 0x1107a4e0; continue;
 }
 0x1107a4e0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a4ec); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a4ef; continue;
 }
 0x1107a4ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a4f7); f_1109db90(cpu);
  pc = 0x1107a50e; continue;
 }
 0x1107a4f9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a505); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107a50e; continue;
 }
 0x1107a50e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107a52e); f_1108b090(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a540); }
 let mut pc: u32 = 0x1107a540;
 loop { match pc {
 0x1107a540 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x1107a579; continue; }
  pc = 0x1107a555; continue;
 }
 0x1107a555 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a579; continue; }
  pc = 0x1107a55c; continue;
 }
 0x1107a55c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a56f; continue; }
  pc = 0x1107a560; continue;
 }
 0x1107a560 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a56c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a56f; continue;
 }
 0x1107a56f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107a577); f_1109db90(cpu);
  pc = 0x1107a58e; continue;
 }
 0x1107a579 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107a585); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107a58e; continue;
 }
 0x1107a58e => {
  { let v = cpu.st(0); cpu.wf32(0x118u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = 0x118u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x90u32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107a5b1); f_1108b090(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a5c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a5c0); }
 let mut pc: u32 = 0x1107a5c0;
 loop { match pc {
 0x1107a5c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a5f9; continue; }
  pc = 0x1107a5d5; continue;
 }
 0x1107a5d5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a5f9; continue; }
  pc = 0x1107a5dc; continue;
 }
 0x1107a5dc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a5ef; continue; }
  pc = 0x1107a5e0; continue;
 }
 0x1107a5e0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a5ec); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a5ef; continue;
 }
 0x1107a5ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a5f7); f_1109daa0(cpu);
  pc = 0x1107a60a; continue;
 }
 0x1107a5f9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a605); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107a60a; continue;
 }
 0x1107a60a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107a62a); f_1108b090(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a640); }
 let mut pc: u32 = 0x1107a640;
 loop { match pc {
 0x1107a640 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a689; continue; }
  pc = 0x1107a655; continue;
 }
 0x1107a655 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a689; continue; }
  pc = 0x1107a65c; continue;
 }
 0x1107a65c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a66f; continue; }
  pc = 0x1107a660; continue;
 }
 0x1107a660 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a66c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107a66f; continue;
 }
 0x1107a66f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a677); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x154u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.st(0); cpu.wf32(0x158u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107a689 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a695); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x154u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.st(0); cpu.wf32(0x158u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a6b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a6b0); }
 let mut pc: u32 = 0x1107a6b0;
 loop { match pc {
 0x1107a6b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a6ff; continue; }
  pc = 0x1107a6c3; continue;
 }
 0x1107a6c3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107a6ff; continue; }
  pc = 0x1107a6cb; continue;
 }
 0x1107a6cb => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107a6e0; continue; }
  pc = 0x1107a6d0; continue;
 }
 0x1107a6d0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a6dd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a6e0; continue;
 }
 0x1107a6e0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107a6ed); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1107a728; continue;
 }
 0x1107a6ff => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a70c); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107a728; continue;
 }
 0x1107a728 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  if cpu.zf { pc = 0x1107a789; continue; }
  pc = 0x1107a74c; continue;
 }
 0x1107a74c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a789; continue; }
  pc = 0x1107a753; continue;
 }
 0x1107a753 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a767; continue; }
  pc = 0x1107a757; continue;
 }
 0x1107a757 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a764); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a767; continue;
 }
 0x1107a767 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107a777); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x1107a7b1; continue;
 }
 0x1107a789 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a795); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107a7b1; continue;
 }
 0x1107a7b1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(0x1107a803); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a810); }
 let mut pc: u32 = 0x1107a810;
 loop { match pc {
 0x1107a810 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a861; continue; }
  pc = 0x1107a828; continue;
 }
 0x1107a828 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a861; continue; }
  pc = 0x1107a82f; continue;
 }
 0x1107a82f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a842; continue; }
  pc = 0x1107a833; continue;
 }
 0x1107a833 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a83f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a842; continue;
 }
 0x1107a842 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107a84f); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1107a889; continue;
 }
 0x1107a861 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a86d); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107a889; continue;
 }
 0x1107a889 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x1107a8d9); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a8f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a8f0); }
 let mut pc: u32 = 0x1107a8f0;
 loop { match pc {
 0x1107a8f0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107a941; continue; }
  pc = 0x1107a908; continue;
 }
 0x1107a908 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107a941; continue; }
  pc = 0x1107a90f; continue;
 }
 0x1107a90f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a922; continue; }
  pc = 0x1107a913; continue;
 }
 0x1107a913 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a91f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107a922; continue;
 }
 0x1107a922 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107a92f); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1107a969; continue;
 }
 0x1107a941 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a94d); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107a969; continue;
 }
 0x1107a969 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x1107a9b5); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107a9c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107a9c0); }
 let mut pc: u32 = 0x1107a9c0;
 loop { match pc {
 0x1107a9c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107aa0d; continue; }
  pc = 0x1107a9d5; continue;
 }
 0x1107a9d5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107aa0d; continue; }
  pc = 0x1107a9dc; continue;
 }
 0x1107a9dc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107a9ef; continue; }
  pc = 0x1107a9e0; continue;
 }
 0x1107a9e0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107a9ec); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107a9ef; continue;
 }
 0x1107a9ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107a9f7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107aa07); f_1106b1e0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107aa0d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107aa19); f_110a18f0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107aa30); f_1106b1e0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107aa40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107aa40); }
 let mut pc: u32 = 0x1107aa40;
 loop { match pc {
 0x1107aa40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107aa8d; continue; }
  pc = 0x1107aa55; continue;
 }
 0x1107aa55 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107aa8d; continue; }
  pc = 0x1107aa5c; continue;
 }
 0x1107aa5c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107aa6f; continue; }
  pc = 0x1107aa60; continue;
 }
 0x1107aa60 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107aa6c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107aa6f; continue;
 }
 0x1107aa6f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107aa77); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107aa87); f_11076860(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107aa8d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107aa99); f_110a18f0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107aab0); f_11076860(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107aac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107aac0); }
 let mut pc: u32 = 0x1107aac0;
 loop { match pc {
 0x1107aac0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107ab0b; continue; }
  pc = 0x1107aad8; continue;
 }
 0x1107aad8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107ab0b; continue; }
  pc = 0x1107aadf; continue;
 }
 0x1107aadf => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107aaf2; continue; }
  pc = 0x1107aae3; continue;
 }
 0x1107aae3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107aaef); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107aaf2; continue;
 }
 0x1107aaf2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107aaff); f_1109dc90(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  pc = 0x1107ab2b; continue;
 }
 0x1107ab0b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107ab17); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107ab2b; continue;
 }
 0x1107ab2b => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.push(0x1107ab3f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ab50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ab50); }
 let mut pc: u32 = 0x1107ab50;
 loop { match pc {
 0x1107ab50 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107ab95; continue; }
  pc = 0x1107ab65; continue;
 }
 0x1107ab65 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107ab95; continue; }
  pc = 0x1107ab6c; continue;
 }
 0x1107ab6c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107ab7f; continue; }
  pc = 0x1107ab70; continue;
 }
 0x1107ab70 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107ab7c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107ab7f; continue;
 }
 0x1107ab7f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107ab87); f_1109d800(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107ab8f); f_11075300(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107ab95 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107aba1); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107abb1); f_11075300(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107abc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107abc0); }
 let mut pc: u32 = 0x1107abc0;
 loop { match pc {
 0x1107abc0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107ac05; continue; }
  pc = 0x1107abd5; continue;
 }
 0x1107abd5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107ac05; continue; }
  pc = 0x1107abdc; continue;
 }
 0x1107abdc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107abef; continue; }
  pc = 0x1107abe0; continue;
 }
 0x1107abe0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107abec); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107abef; continue;
 }
 0x1107abef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107abf7); f_1109d800(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107abff); f_11075170(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107ac05 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107ac11); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107ac21); f_11075170(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ac30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ac30); }
 let mut pc: u32 = 0x1107ac30;
 loop { match pc {
 0x1107ac30 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107ac75; continue; }
  pc = 0x1107ac45; continue;
 }
 0x1107ac45 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107ac75; continue; }
  pc = 0x1107ac4c; continue;
 }
 0x1107ac4c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107ac5f; continue; }
  pc = 0x1107ac50; continue;
 }
 0x1107ac50 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107ac5c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107ac5f; continue;
 }
 0x1107ac5f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107ac67); f_1109d800(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107ac6f); f_11075610(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107ac75 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107ac81); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107ac91); f_11075610(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107aca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107aca0); }
 let mut pc: u32 = 0x1107aca0;
 loop { match pc {
 0x1107aca0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107aceb; continue; }
  pc = 0x1107acb8; continue;
 }
 0x1107acb8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107aceb; continue; }
  pc = 0x1107acbf; continue;
 }
 0x1107acbf => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107acd2; continue; }
  pc = 0x1107acc3; continue;
 }
 0x1107acc3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107accf); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107acd2; continue;
 }
 0x1107acd2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107acdf); f_1109dc90(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  pc = 0x1107ad0b; continue;
 }
 0x1107aceb => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107acf7); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107ad0b; continue;
 }
 0x1107ad0b => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.push(0x1107ad1f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ad30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ad30); }
 let mut pc: u32 = 0x1107ad30;
 loop { match pc {
 0x1107ad30 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1107ad9e; continue; }
  pc = 0x1107ad53; continue;
 }
 0x1107ad53 => {
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107ad9e; continue; }
  pc = 0x1107ad58; continue;
 }
 0x1107ad58 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xecu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = 0xecu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1107ad9e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11176ea0u32; cpu.push(v); }
  { let v = 0x11176e8cu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107adaf); f_11065d70(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ade0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ade0); }
 let mut pc: u32 = 0x1107ade0;
 loop { match pc {
 0x1107ade0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107ae46; continue; }
  pc = 0x1107ade8; continue;
 }
 0x1107ade8 => {
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107ae46; continue; }
  pc = 0x1107aded; continue;
 }
 0x1107aded => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xecu32.wrapping_add(cpu.edi).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xf4u32.wrapping_add(cpu.edi).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = 0x128u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = 0xecu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107ae3c); f_110ddb60(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1107ae46 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11176ea0u32; cpu.push(v); }
  { let v = 0x11176eccu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107ae57); f_11065d70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ae60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ae60); }
 let mut pc: u32 = 0x1107ae60;
 loop { match pc {
 0x1107ae60 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107af6c; continue; }
  pc = 0x1107ae90; continue;
 }
 0x1107ae90 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107af6c; continue; }
  pc = 0x1107ae9c; continue;
 }
 0x1107ae9c => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  { let v = cpu.ebx; cpu.push(v); }
  if (cpu.sf != cpu.of) { pc = 0x1107aec3; continue; }
  pc = 0x1107aea2; continue;
 }
 0x1107aea2 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107aeb7; continue; }
  pc = 0x1107aea7; continue;
 }
 0x1107aea7 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107aeb4); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107aeb7; continue;
 }
 0x1107aeb7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107aebf); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1107aed5; continue;
 }
 0x1107aec3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107aed0); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1107aed5; continue;
 }
 0x1107aed5 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107af1b; continue; }
  pc = 0x1107aedc; continue;
 }
 0x1107aedc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107af1b; continue; }
  pc = 0x1107aee4; continue;
 }
 0x1107aee4 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107aef9; continue; }
  pc = 0x1107aee9; continue;
 }
 0x1107aee9 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107aef6); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107aef9; continue;
 }
 0x1107aef9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107af09); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1107af44; continue;
 }
 0x1107af1b => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107af28); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107af44; continue;
 }
 0x1107af44 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107af6b); f_1107ade0(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1107af6c; continue;
 }
 0x1107af6c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107af80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107af80); }
 let mut pc: u32 = 0x1107af80;
 loop { match pc {
 0x1107af80 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107af9e; continue; }
  pc = 0x1107af88; continue;
 }
 0x1107af88 => {
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107af9e; continue; }
  pc = 0x1107af8d; continue;
 }
 0x1107af8d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xd8u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1107af9e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11176ea0u32; cpu.push(v); }
  { let v = 0x11176ee0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107afaf); f_11065d70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107afc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107afc0); }
 let mut pc: u32 = 0x1107afc0;
 loop { match pc {
 0x1107afc0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x68u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x6cu32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107afe2; continue;
 }
 0x1107afe2 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1107afed; continue; }
  pc = 0x1107afe9; continue;
 }
 0x1107afe9 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107aff0; continue;
 }
 0x1107afed => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x1107aff0; continue;
 }
 0x1107aff0 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1107b0ac; continue; }
  pc = 0x1107aff8; continue;
 }
 0x1107aff8 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107b02e; continue; }
  pc = 0x1107affc; continue;
 }
 0x1107affc => {
  { cpu.sub32(cpu.edi, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107b02e; continue; }
  pc = 0x1107b001; continue;
 }
 0x1107b001 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x1107b02e; continue; }
  pc = 0x1107b008; continue;
 }
 0x1107b008 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107b010; continue; }
  pc = 0x1107b00c; continue;
 }
 0x1107b00c => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107b020; continue; }
  pc = 0x1107b010; continue;
 }
 0x1107b010 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107b01d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107b020; continue;
 }
 0x1107b020 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x1107b02c); f_1109d800(cpu);
  pc = 0x1107b042; continue;
 }
 0x1107b02e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107b03a); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x1107b042; continue;
 }
 0x1107b042 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0x11172a40u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1107afe2; continue;
 }
 0x1107b0ac => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107b0e2; continue; }
  pc = 0x1107b0b8; continue;
 }
 0x1107b0b8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107b0e2; continue; }
  pc = 0x1107b0bf; continue;
 }
 0x1107b0bf => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107b0d3; continue; }
  pc = 0x1107b0c3; continue;
 }
 0x1107b0c3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107b0d0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107b0d3; continue;
 }
 0x1107b0d3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107b0de); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1107b0f6; continue;
 }
 0x1107b0e2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107b0ee); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  pc = 0x1107b0f6; continue;
 }
 0x1107b0f6 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107b126; continue; }
  pc = 0x1107b0fd; continue;
 }
 0x1107b0fd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107b126; continue; }
  pc = 0x1107b109; continue;
 }
 0x1107b109 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107b11c; continue; }
  pc = 0x1107b10d; continue;
 }
 0x1107b10d => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107b119); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107b11c; continue;
 }
 0x1107b11c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107b124); f_1109d800(cpu);
  pc = 0x1107b13b; continue;
 }
 0x1107b126 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107b133); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x1107b13b; continue;
 }
 0x1107b13b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196b18u32); cpu.push(0x1107b156); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x68u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107b170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107b170); }
 let mut pc: u32 = 0x1107b170;
 loop { match pc {
 0x1107b170 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107b1b7; continue; }
  pc = 0x1107b185; continue;
 }
 0x1107b185 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107b1b7; continue; }
  pc = 0x1107b18c; continue;
 }
 0x1107b18c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107b19f; continue; }
  pc = 0x1107b190; continue;
 }
 0x1107b190 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107b19c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107b19f; continue;
 }
 0x1107b19f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107b1a7); f_1109d800(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107b1ae); f_1108b460(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107b1b7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107b1c3); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107b1d2); f_1108b460(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107b1e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107b1e0); }
 let mut pc: u32 = 0x1107b1e0;
 loop { match pc {
 0x1107b1e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107b1ef); f_1107afc0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107b231; continue; }
  pc = 0x1107b1fb; continue;
 }
 0x1107b1fb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107b231; continue; }
  pc = 0x1107b202; continue;
 }
 0x1107b202 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107b216; continue; }
  pc = 0x1107b206; continue;
 }
 0x1107b206 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107b213); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107b216; continue;
 }
 0x1107b216 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107b221); f_1109d800(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107b228); f_1108b460(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107b231 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107b23d); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107b24c); f_1108b460(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107b260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107b260); }
 let mut pc: u32 = 0x1107b260;
 loop { match pc {
 0x1107b260 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a638u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107b299); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x1107b4b2; continue; }
  pc = 0x1107b2b2; continue;
 }
 0x1107b2b2 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107b4b2; continue; }
  pc = 0x1107b2bb; continue;
 }
 0x1107b2bb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196b40u32); cpu.push(0x1107b2c5); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1107b451; continue; }
  pc = 0x1107b2d0; continue;
 }
 0x1107b2d0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107b2ec); f_11025d80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x1107b319; continue; }
  pc = 0x1107b2f9; continue;
 }
 0x1107b2f9 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107b305); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1107b40a; continue;
 }
 0x1107b319 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1107b36c; continue; }
  pc = 0x1107b321; continue;
 }
 0x1107b321 => {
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
  cpu.push(0x1107b33d); f_11116d20(cpu);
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
  pc = 0x1107b402; continue;
 }
 0x1107b36c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1107b40a; continue; }
  pc = 0x1107b374; continue;
 }
 0x1107b374 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107b37d); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1107b3bc; continue; }
  pc = 0x1107b387; continue;
 }
 0x1107b387 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1107b3bc; continue; }
  pc = 0x1107b390; continue;
 }
 0x1107b390 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1107b3ae; continue; }
  pc = 0x1107b39c; continue;
 }
 0x1107b39c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1107b39c; continue; }
  pc = 0x1107b3ae; continue;
 }
 0x1107b3ae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1107b406; continue;
 }
 0x1107b3bc => {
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
  cpu.push(0x1107b3d8); f_11116d20(cpu);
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
  pc = 0x1107b402; continue;
 }
 0x1107b402 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x1107b406; continue;
 }
 0x1107b406 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x1107b40a; continue;
 }
 0x1107b40a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1107b437; continue; }
  pc = 0x1107b417; continue;
 }
 0x1107b417 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x1107b433; continue; }
  pc = 0x1107b428; continue;
 }
 0x1107b428 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1107b433; continue; }
  pc = 0x1107b42c; continue;
 }
 0x1107b42c => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1107b433); f_11007780(cpu);
  pc = 0x1107b433; continue;
 }
 0x1107b433 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107b437; continue;
 }
 0x1107b437 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1107b44a; continue; }
  pc = 0x1107b43f; continue;
 }
 0x1107b43f => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107b44a; continue; }
  pc = 0x1107b444; continue;
 }
 0x1107b444 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x1107b451; continue; }
  pc = 0x1107b44a; continue;
 }
 0x1107b44a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1107b4c5; continue; }
  pc = 0x1107b451; continue;
 }
 0x1107b451 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x1107b476; continue; }
  pc = 0x1107b459; continue;
 }
 0x1107b459 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3ffu32; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  pc = 0x1107b48e; continue;
 }
 0x1107b476 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107b48e; continue;
 }
 0x1107b48e => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196b54u32); cpu.push(0x1107b4ad); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x1107b4c5; continue;
 }
 0x1107b4b2 => {
  { let v = 0x11176efcu32; cpu.push(v); }
  { let v = 0x11176ef4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107b4c2); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107b4c5; continue;
 }
 0x1107b4c5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1107b502; continue; }
  pc = 0x1107b4d1; continue;
 }
 0x1107b4d1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x1107b4fe; continue; }
  pc = 0x1107b4e2; continue;
 }
 0x1107b4e2 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x1107b4fe; continue; }
  pc = 0x1107b4e6; continue;
 }
 0x1107b4e6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1107b4f5; continue; }
  pc = 0x1107b4ec; continue;
 }
 0x1107b4ec => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107b4f2); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1107b4f5; continue;
 }
 0x1107b4f5 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107b4fb); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1107b4fe; continue;
 }
 0x1107b4fe => {
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107b502; continue;
 }
 0x1107b502 => {
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107b527; continue; }
  pc = 0x1107b50e; continue;
 }
 0x1107b50e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.sf { pc = 0x1107b527; continue; }
  pc = 0x1107b517; continue;
 }
 0x1107b517 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1107b51e); f_1100a5a0(cpu);
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107b524); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1107b527; continue;
 }
 0x1107b527 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(24);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107b540(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107b540); }
 let mut pc: u32 = 0x1107b540;
 loop { match pc {
 0x1107b540 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x1107b569; continue; }
  pc = 0x1107b54e; continue;
 }
 0x1107b54e => {
  { let v = 0x11176f10u32; cpu.push(v); }
  { let v = 0x11174ce8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107b55e); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107b561; continue;
 }
 0x1107b561 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 0x1107b569 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.eax)), 0x3ffu32); }
  if cpu.zf { pc = 0x1107b57f; continue; }
  pc = 0x1107b578; continue;
 }
 0x1107b578 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107b57f); f_1107b6e0(cpu);
  pc = 0x1107b57f; continue;
 }
 0x1107b57f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x1107b58f; continue; }
  pc = 0x1107b588; continue;
 }
 0x1107b588 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107b58f; continue;
 }
 0x1107b58f => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x1107b59b; continue; }
  pc = 0x1107b593; continue;
 }
 0x1107b593 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1107b5ac; continue; }
  pc = 0x1107b59b; continue;
 }
 0x1107b59b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107b5a9); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107b5ac; continue;
 }
 0x1107b5ac => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.ebp.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xf0u32.wrapping_add(cpu.ebx)), 0x8u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107b561; continue; }
  pc = 0x1107b5ce; continue;
 }
 0x1107b5ce => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  pc = 0x1107b5d7; continue;
 }
 0x1107b5d7 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x3ffu32); }
  if cpu.zf { pc = 0x1107b5e8; continue; }
  pc = 0x1107b5df; continue;
 }
 0x1107b5df => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.edi, 0x8u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107b5d7; continue; }
  pc = 0x1107b5e8; continue;
 }
 0x1107b5e8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xa0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107b5fa); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xf4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xf0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xf0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xa4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xacu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x1107b64e); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(28);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107b660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107b660); }
 let mut pc: u32 = 0x1107b660;
 loop { match pc {
 0x1107b660 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x8u32; cpu.ebx = v; }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  pc = 0x1107b671; continue;
 }
 0x1107b671 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3ffu32); }
  if cpu.zf { pc = 0x1107b6c4; continue; }
  pc = 0x1107b67b; continue;
 }
 0x1107b67b => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1107b687; continue; }
  pc = 0x1107b67f; continue;
 }
 0x1107b67f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1107b698; continue; }
  pc = 0x1107b687; continue;
 }
 0x1107b687 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107b695); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107b698; continue;
 }
 0x1107b698 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107b6be; continue; }
  pc = 0x1107b6b4; continue;
 }
 0x1107b6b4 => {
  { let v = 0x111a8750u32; cpu.push(v); }
  cpu.push(0x1107b6be); f_1100bde0(cpu);
  pc = 0x1107b6be; continue;
 }
 0x1107b6be => {
  { let v: u32 = 0x3ffu32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1107b6c4; continue;
 }
 0x1107b6c4 => {
  { let v: u32 = cpu.add32(cpu.edi, 0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1107b671; continue; }
  pc = 0x1107b6ca; continue;
 }
 0x1107b6ca => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xf0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107b6e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107b6e0); }
 let mut pc: u32 = 0x1107b6e0;
 loop { match pc {
 0x1107b6e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3ffu32); }
  if cpu.zf { pc = 0x1107b7a4; continue; }
  pc = 0x1107b6fa; continue;
 }
 0x1107b6fa => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1107b706; continue; }
  pc = 0x1107b6fe; continue;
 }
 0x1107b6fe => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1107b717; continue; }
  pc = 0x1107b706; continue;
 }
 0x1107b706 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107b714); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107b717; continue;
 }
 0x1107b717 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107b7a4; continue; }
  pc = 0x1107b732; continue;
 }
 0x1107b732 => {
  { let v: u32 = cpu.r32(0xf0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  pc = 0x1107b740; continue;
 }
 0x1107b740 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3ffu32); }
  if cpu.zf { pc = 0x1107b752; continue; }
  pc = 0x1107b74a; continue;
 }
 0x1107b74a => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if cpu.zf { pc = 0x1107b75d; continue; }
  pc = 0x1107b74f; continue;
 }
 0x1107b74f => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if cpu.zf { pc = 0x1107b775; continue; }
  pc = 0x1107b752; continue;
 }
 0x1107b752 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107b740; continue; }
  pc = 0x1107b75b; continue;
 }
 0x1107b75b => {
  pc = 0x1107b775; continue;
 }
 0x1107b75d => {
  { let v: u32 = 0x3ffu32; cpu.w32(0xf4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xf0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xf0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1107b775; continue;
 }
 0x1107b775 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x80u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x3ffu32; cpu.w32(0xa0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x1107b7a4); cpu.call(t);
  pc = 0x1107b7a4; continue;
 }
 0x1107b7a4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107b7b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107b7b0); }
 let mut pc: u32 = 0x1107b7b0;
 loop { match pc {
 0x1107b7b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = 0x24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107b7d1; continue;
 }
 0x1107b7d1 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1107b7dc; continue; }
  pc = 0x1107b7d8; continue;
 }
 0x1107b7d8 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107b7df; continue;
 }
 0x1107b7dc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x1107b7df; continue;
 }
 0x1107b7df => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1107b93a; continue; }
  pc = 0x1107b7e7; continue;
 }
 0x1107b7e7 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107b81f; continue; }
  pc = 0x1107b7eb; continue;
 }
 0x1107b7eb => {
  { cpu.sub32(cpu.edi, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107b81f; continue; }
  pc = 0x1107b7f0; continue;
 }
 0x1107b7f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1107b81f; continue; }
  pc = 0x1107b7f7; continue;
 }
 0x1107b7f7 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107b7ff; continue; }
  pc = 0x1107b7fb; continue;
 }
 0x1107b7fb => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107b80f; continue; }
  pc = 0x1107b7ff; continue;
 }
 0x1107b7ff => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107b80c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107b80f; continue;
 }
 0x1107b80f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x1107b81b); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107b833; continue;
 }
 0x1107b81f => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107b82b); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x1107b833; continue;
 }
 0x1107b833 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1107b861; continue; }
  pc = 0x1107b83b; continue;
 }
 0x1107b83b => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1107b85a; continue; }
  pc = 0x1107b840; continue;
 }
 0x1107b840 => {
  { let v = 0x11176f74u32; cpu.push(v); }
  { let v = 0x11176f64u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107b850); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  pc = 0x1107b867; continue;
 }
 0x1107b85a => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x1107b866; continue;
 }
 0x1107b861 => {
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  pc = 0x1107b866; continue;
 }
 0x1107b866 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1107b867; continue;
 }
 0x1107b867 => {
  { let v = 0x11176f5cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107b872); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107b880; continue; }
  pc = 0x1107b879; continue;
 }
 0x1107b879 => {
  { let v: u32 = 0x200u32; cpu.edi = v; }
  pc = 0x1107b8f7; continue;
 }
 0x1107b880 => {
  { let v = 0x111730d4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107b88b); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107b899; continue; }
  pc = 0x1107b892; continue;
 }
 0x1107b892 => {
  { let v: u32 = 0x800u32; cpu.edi = v; }
  pc = 0x1107b8f7; continue;
 }
 0x1107b899 => {
  { let v = 0x11176f50u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107b8a4); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107b8b2; continue; }
  pc = 0x1107b8ab; continue;
 }
 0x1107b8ab => {
  { let v: u32 = 0x400u32; cpu.edi = v; }
  pc = 0x1107b8f7; continue;
 }
 0x1107b8b2 => {
  { let v = 0x11176f48u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107b8bd); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107b8cb; continue; }
  pc = 0x1107b8c4; continue;
 }
 0x1107b8c4 => {
  { let v: u32 = 0x80000u32; cpu.edi = v; }
  pc = 0x1107b8f7; continue;
 }
 0x1107b8cb => {
  { let v = 0x11176f44u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107b8d6); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107b8e4; continue; }
  pc = 0x1107b8dd; continue;
 }
 0x1107b8dd => {
  { let v: u32 = 0x8u32; cpu.edi = v; }
  pc = 0x1107b8f7; continue;
 }
 0x1107b8e4 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11176f30u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  cpu.push(0x1107b8f4); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107b8f7; continue;
 }
 0x1107b8f7 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if cpu.zf { pc = 0x1107b90b; continue; }
  pc = 0x1107b8fa; continue;
 }
 0x1107b8fa => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1107b91f; continue; }
  pc = 0x1107b8fd; continue;
 }
 0x1107b8fd => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  pc = 0x1107b919; continue;
 }
 0x1107b90b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  pc = 0x1107b919; continue;
 }
 0x1107b919 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x160u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107b91f; continue;
 }
 0x1107b91f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1107b7d1; continue;
 }
 0x1107b93a => {
  { let v: u32 = cpu.r32(0x111a53f0u32); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107b963; continue; }
  pc = 0x1107b94b; continue;
 }
 0x1107b94b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x6u8); }
  if cpu.zf { pc = 0x1107b963; continue; }
  pc = 0x1107b95a; continue;
 }
 0x1107b95a => {
  { let v: u8 = ((cpu.eax >> 8) as u8) & 0xf9u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1107b963; continue;
 }
 0x1107b963 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107b970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107b970); }
 let mut pc: u32 = 0x1107b970;
 loop { match pc {
 0x1107b970 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107b995; continue;
 }
 0x1107b995 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1107b9a0; continue; }
  pc = 0x1107b99c; continue;
 }
 0x1107b99c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107b9a3; continue;
 }
 0x1107b9a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x1107b9a3; continue;
 }
 0x1107b9a3 => {
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1107baaf; continue; }
  pc = 0x1107b9ab; continue;
 }
 0x1107b9ab => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107b9e3; continue; }
  pc = 0x1107b9af; continue;
 }
 0x1107b9af => {
  { cpu.sub32(cpu.edi, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107b9e3; continue; }
  pc = 0x1107b9b4; continue;
 }
 0x1107b9b4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x1107b9e3; continue; }
  pc = 0x1107b9bb; continue;
 }
 0x1107b9bb => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107b9c3; continue; }
  pc = 0x1107b9bf; continue;
 }
 0x1107b9bf => {
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107b9d3; continue; }
  pc = 0x1107b9c3; continue;
 }
 0x1107b9c3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107b9d0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107b9d3; continue;
 }
 0x1107b9d3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x1107b9df); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107b9f7; continue;
 }
 0x1107b9e3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107b9ef); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x1107b9f7; continue;
 }
 0x1107b9f7 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1107ba25; continue; }
  pc = 0x1107b9ff; continue;
 }
 0x1107b9ff => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1107ba1e; continue; }
  pc = 0x1107ba04; continue;
 }
 0x1107ba04 => {
  { let v = 0x11176f74u32; cpu.push(v); }
  { let v = 0x11176fd4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107ba14); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x2u32; cpu.edi = v; }
  pc = 0x1107ba2b; continue;
 }
 0x1107ba1e => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x1107ba2a; continue;
 }
 0x1107ba25 => {
  { let v: u32 = 0x2u32; cpu.edi = v; }
  pc = 0x1107ba2a; continue;
 }
 0x1107ba2a => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1107ba2b; continue;
 }
 0x1107ba2b => {
  { let v = 0x11176fc8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107ba36); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107ba45; continue; }
  pc = 0x1107ba3d; continue;
 }
 0x1107ba3d => {
  { let v: u32 = 0x8u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107ba45; continue;
 }
 0x1107ba45 => {
  { let v = 0x11176fbcu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107ba50); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107ba62; continue; }
  pc = 0x1107ba57; continue;
 }
 0x1107ba57 => {
  { let v: u32 = 0x10u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107ba77; continue;
 }
 0x1107ba62 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11176fa8u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x1107ba70); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107ba77; continue;
 }
 0x1107ba77 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if cpu.zf { pc = 0x1107ba8b; continue; }
  pc = 0x1107ba7a; continue;
 }
 0x1107ba7a => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.zf { pc = 0x1107ba9c; continue; }
  pc = 0x1107ba7d; continue;
 }
 0x1107ba7d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx | cpu.ecx; cpu.edx = v; }
  pc = 0x1107ba99; continue;
 }
 0x1107ba8b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  pc = 0x1107ba99; continue;
 }
 0x1107ba99 => {
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107ba9c; continue;
 }
 0x1107ba9c => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1107b995; continue;
 }
 0x1107baaf => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107bac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107bac0); }
 let mut pc: u32 = 0x1107bac0;
 loop { match pc {
 0x1107bac0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = 0x24u32; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107bae3; continue;
 }
 0x1107bae3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1107baee; continue; }
  pc = 0x1107baea; continue;
 }
 0x1107baea => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107baf1; continue;
 }
 0x1107baee => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x1107baf1; continue;
 }
 0x1107baf1 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1107bd2a; continue; }
  pc = 0x1107baf9; continue;
 }
 0x1107baf9 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107bb31; continue; }
  pc = 0x1107bafd; continue;
 }
 0x1107bafd => {
  { cpu.sub32(cpu.edi, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107bb31; continue; }
  pc = 0x1107bb02; continue;
 }
 0x1107bb02 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1107bb31; continue; }
  pc = 0x1107bb09; continue;
 }
 0x1107bb09 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107bb11; continue; }
  pc = 0x1107bb0d; continue;
 }
 0x1107bb0d => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107bb21; continue; }
  pc = 0x1107bb11; continue;
 }
 0x1107bb11 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107bb1e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107bb21; continue;
 }
 0x1107bb21 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x1107bb2d); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107bb45; continue;
 }
 0x1107bb31 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107bb3d); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x1107bb45; continue;
 }
 0x1107bb45 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1107bb73; continue; }
  pc = 0x1107bb4d; continue;
 }
 0x1107bb4d => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1107bb6c; continue; }
  pc = 0x1107bb52; continue;
 }
 0x1107bb52 => {
  { let v = 0x11176f74u32; cpu.push(v); }
  { let v = 0x111770a0u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107bb62); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x2u32; cpu.edi = v; }
  pc = 0x1107bb79; continue;
 }
 0x1107bb6c => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x1107bb78; continue;
 }
 0x1107bb73 => {
  { let v: u32 = 0x2u32; cpu.edi = v; }
  pc = 0x1107bb78; continue;
 }
 0x1107bb78 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1107bb79; continue;
 }
 0x1107bb79 => {
  { let v = 0x11177094u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bb84); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bb95; continue; }
  pc = 0x1107bb8b; continue;
 }
 0x1107bb8b => {
  { let v: u32 = 0x80u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bb95 => {
  { let v = 0x11177084u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bba0); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bbb1; continue; }
  pc = 0x1107bba7; continue;
 }
 0x1107bba7 => {
  { let v: u32 = 0x200u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bbb1 => {
  { let v = 0x11177078u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bbbc); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bbcd; continue; }
  pc = 0x1107bbc3; continue;
 }
 0x1107bbc3 => {
  { let v: u32 = 0x100u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bbcd => {
  { let v = 0x11177068u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bbd8); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bbe9; continue; }
  pc = 0x1107bbdf; continue;
 }
 0x1107bbdf => {
  { let v: u32 = 0x8u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bbe9 => {
  { let v = 0x1117705cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bbf4); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bc05; continue; }
  pc = 0x1107bbfb; continue;
 }
 0x1107bbfb => {
  { let v: u32 = 0x8000u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bc05 => {
  { let v = 0x11177050u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bc10); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bc21; continue; }
  pc = 0x1107bc17; continue;
 }
 0x1107bc17 => {
  { let v: u32 = 0x2000u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bc21 => {
  { let v = 0x11177044u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bc2c); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bc3d; continue; }
  pc = 0x1107bc33; continue;
 }
 0x1107bc33 => {
  { let v: u32 = 0x40000u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bc3d => {
  { let v = 0x11177038u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bc48); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bc59; continue; }
  pc = 0x1107bc4f; continue;
 }
 0x1107bc4f => {
  { let v: u32 = 0x20000u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bc59 => {
  { let v = 0x11177020u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bc64); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bc72; continue; }
  pc = 0x1107bc6b; continue;
 }
 0x1107bc6b => {
  { let v: u32 = 0x1000000u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bc72 => {
  { let v = 0x11177008u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bc7d); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bc8b; continue; }
  pc = 0x1107bc84; continue;
 }
 0x1107bc84 => {
  { let v: u32 = 0x2000000u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bc8b => {
  { let v = 0x11177000u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bc96); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bca4; continue; }
  pc = 0x1107bc9d; continue;
 }
 0x1107bc9d => {
  { let v: u32 = 0x800u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bca4 => {
  { let v = 0x11176ff0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bcaf); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bcbd; continue; }
  pc = 0x1107bcb6; continue;
 }
 0x1107bcb6 => {
  { let v: u32 = 0x4000000u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bcbd => {
  { let v = 0x11176fe4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107bcc8); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107bcd6; continue; }
  pc = 0x1107bccf; continue;
 }
 0x1107bccf => {
  { let v: u32 = 0x8000000u32; cpu.ebx = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bcd6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11176fa8u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x1107bce4); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107bce7; continue;
 }
 0x1107bce7 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1107bcfe; continue; }
  pc = 0x1107bcec; continue;
 }
 0x1107bcec => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1107bd0f; continue; }
  pc = 0x1107bcef; continue;
 }
 0x1107bcef => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  pc = 0x1107bd0f; continue;
 }
 0x1107bcfe => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)) & cpu.ecx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  pc = 0x1107bd0f; continue;
 }
 0x1107bd0f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1107bae3; continue;
 }
 0x1107bd2a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107bd40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107bd40); }
 let mut pc: u32 = 0x1107bd40;
 loop { match pc {
 0x1107bd40 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107bd65; continue;
 }
 0x1107bd65 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1107bd70; continue; }
  pc = 0x1107bd6c; continue;
 }
 0x1107bd6c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107bd73; continue;
 }
 0x1107bd70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x1107bd73; continue;
 }
 0x1107bd73 => {
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1107be83; continue; }
  pc = 0x1107bd7b; continue;
 }
 0x1107bd7b => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107bdb3; continue; }
  pc = 0x1107bd7f; continue;
 }
 0x1107bd7f => {
  { cpu.sub32(cpu.edi, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107bdb3; continue; }
  pc = 0x1107bd84; continue;
 }
 0x1107bd84 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x1107bdb3; continue; }
  pc = 0x1107bd8b; continue;
 }
 0x1107bd8b => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107bd93; continue; }
  pc = 0x1107bd8f; continue;
 }
 0x1107bd8f => {
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107bda3; continue; }
  pc = 0x1107bd93; continue;
 }
 0x1107bd93 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107bda0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107bda3; continue;
 }
 0x1107bda3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x1107bdaf); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107bdc7; continue;
 }
 0x1107bdb3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107bdbf); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x1107bdc7; continue;
 }
 0x1107bdc7 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1107bdf5; continue; }
  pc = 0x1107bdcf; continue;
 }
 0x1107bdcf => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1107bdee; continue; }
  pc = 0x1107bdd4; continue;
 }
 0x1107bdd4 => {
  { let v = 0x11176f74u32; cpu.push(v); }
  { let v = 0x111770d0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107bde4); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x2u32; cpu.edi = v; }
  pc = 0x1107bdfb; continue;
 }
 0x1107bdee => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x1107bdfa; continue;
 }
 0x1107bdf5 => {
  { let v: u32 = 0x2u32; cpu.edi = v; }
  pc = 0x1107bdfa; continue;
 }
 0x1107bdfa => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1107bdfb; continue;
 }
 0x1107bdfb => {
  { let v = 0x111770c4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107be06); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107be17; continue; }
  pc = 0x1107be0d; continue;
 }
 0x1107be0d => {
  { let v: u32 = 0x4u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107be44; continue;
 }
 0x1107be17 => {
  { let v = 0x111770b8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107be22); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107be33; continue; }
  pc = 0x1107be29; continue;
 }
 0x1107be29 => {
  { let v: u32 = 0x4000u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107be44; continue;
 }
 0x1107be33 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11176fa8u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x1107be41); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107be44; continue;
 }
 0x1107be44 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if cpu.zf { pc = 0x1107be5d; continue; }
  pc = 0x1107be47; continue;
 }
 0x1107be47 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.zf { pc = 0x1107be70; continue; }
  pc = 0x1107be4a; continue;
 }
 0x1107be4a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107be70; continue;
 }
 0x1107be5d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) & cpu.ecx; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107be70; continue;
 }
 0x1107be70 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1107bd65; continue;
 }
 0x1107be83 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x1107bea0; continue; }
  pc = 0x1107be99; continue;
 }
 0x1107be99 => {
  { let v: u32 = 0x13u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107bea0; continue;
 }
 0x1107bea0 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107beb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107beb0); }
 let mut pc: u32 = 0x1107beb0;
 loop { match pc {
 0x1107beb0 => {
  { let v: u8 = cpu.r8(0x160u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if !cpu.zf { pc = 0x1107bee1; continue; }
  pc = 0x1107bebb; continue;
 }
 0x1107bebb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1107bede); f_1108bc00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x1107bee1; continue;
 }
 0x1107bee1 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107bef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107bef0); }
 let mut pc: u32 = 0x1107bef0;
 loop { match pc {
 0x1107bef0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x160u32.wrapping_add(cpu.ebx)), 0x10u8); }
  if !cpu.zf { pc = 0x1107bf53; continue; }
  pc = 0x1107befc; continue;
 }
 0x1107befc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107bf11; continue; }
  pc = 0x1107bf09; continue;
 }
 0x1107bf09 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107bf28; continue; }
  pc = 0x1107bf11; continue;
 }
 0x1107bf11 => {
  { let v = cpu.rf32(0x11154658u32); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1107bf22); f_1107beb0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107bf28 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107bf3e; continue; }
  pc = 0x1107bf2e; continue;
 }
 0x1107bf2e => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107bf3b); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107bf3e; continue;
 }
 0x1107bf3e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107bf46); f_1109db90(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1107bf51); f_1107beb0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1107bf53; continue;
 }
 0x1107bf53 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107bf60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107bf60); }
 let mut pc: u32 = 0x1107bf60;
 loop { match pc {
 0x1107bf60 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x154u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v = 0x41200000u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x1107bfc4); f_11077bc0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107bfd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107bfd0); }
 let mut pc: u32 = 0x1107bfd0;
 loop { match pc {
 0x1107bfd0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a658u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1))), 0x2au8); }
  if !cpu.zf { pc = 0x1107c020; continue; }
  pc = 0x1107c011; continue;
 }
 0x1107c011 => {
  { let v: u32 = 0x1u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1107c20f; continue;
 }
 0x1107c020 => {
  { let v: u32 = 0x1116e450u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107c07b; continue; }
  pc = 0x1107c02d; continue;
 }
 0x1107c02d => {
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
  cpu.push(0x1107c04a); f_11116d20(cpu);
  { let v: u32 = 0x1116e450u32; cpu.edi = v; }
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
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x1107c098; continue;
 }
 0x1107c07b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107c088); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1107c098; continue;
 }
 0x1107c098 => {
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107c0e6; continue; }
  pc = 0x1107c0a4; continue;
 }
 0x1107c0a4 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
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
  cpu.push(0x1107c0c1); f_11116d20(cpu);
  { let v: u32 = cpu.ebx; cpu.edi = v; }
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
  pc = 0x1107c0fc; continue;
 }
 0x1107c0e6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107c0f3); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1107c0fc; continue;
 }
 0x1107c0fc => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x1107c110; continue;
 }
 0x1107c110 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1107c138; continue; }
  pc = 0x1107c11a; continue;
 }
 0x1107c11a => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1107c134; continue; }
  pc = 0x1107c11e; continue;
 }
 0x1107c11e => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1107c138; continue; }
  pc = 0x1107c12a; continue;
 }
 0x1107c12a => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107c110; continue; }
  pc = 0x1107c134; continue;
 }
 0x1107c134 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107c13d; continue;
 }
 0x1107c138 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1107c13d; continue;
 }
 0x1107c13d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107c17f; continue; }
  pc = 0x1107c146; continue;
 }
 0x1107c146 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x1107c173; continue; }
  pc = 0x1107c157; continue;
 }
 0x1107c157 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107c173; continue; }
  pc = 0x1107c15b; continue;
 }
 0x1107c15b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107c16a; continue; }
  pc = 0x1107c161; continue;
 }
 0x1107c161 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107c167); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1107c16a; continue;
 }
 0x1107c16a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107c170); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1107c173; continue;
 }
 0x1107c173 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c17f; continue;
 }
 0x1107c17f => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107c1c0; continue; }
  pc = 0x1107c18b; continue;
 }
 0x1107c18b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x1107c1b8; continue; }
  pc = 0x1107c19c; continue;
 }
 0x1107c19c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107c1b8; continue; }
  pc = 0x1107c1a0; continue;
 }
 0x1107c1a0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107c1af; continue; }
  pc = 0x1107c1a6; continue;
 }
 0x1107c1a6 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107c1ac); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1107c1af; continue;
 }
 0x1107c1af => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107c1b5); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1107c1b8; continue;
 }
 0x1107c1b8 => {
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c1c0; continue;
 }
 0x1107c1c0 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1107c203; continue; }
  pc = 0x1107c1c4; continue;
 }
 0x1107c1c4 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196af8u32); cpu.push(0x1107c1dd); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1107c20d; continue; }
  pc = 0x1107c1e6; continue;
 }
 0x1107c1e6 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x11177130u32; cpu.push(v); }
  { let v = 0x11177120u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107c1fb); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1107c389; continue;
 }
 0x1107c203 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c20d; continue;
 }
 0x1107c20d => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x1107c20f; continue;
 }
 0x1107c20f => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1107c24b; continue; }
  pc = 0x1107c21b; continue;
 }
 0x1107c21b => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1107c241; continue; }
  pc = 0x1107c220; continue;
 }
 0x1107c220 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x11176f74u32; cpu.push(v); }
  { let v = 0x11177104u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107c234); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c254; continue;
 }
 0x1107c241 => {
  { let v: u32 = 0x1u32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c253; continue;
 }
 0x1107c24b => {
  { let v: u32 = 0x2u32; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c253; continue;
 }
 0x1107c253 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1107c254; continue;
 }
 0x1107c254 => {
  { let v = 0x111770fcu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107c25f); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107c271; continue; }
  pc = 0x1107c266; continue;
 }
 0x1107c266 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x1107c2e6; continue;
 }
 0x1107c271 => {
  { let v = 0x111770f4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107c27c); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107c28e; continue; }
  pc = 0x1107c283; continue;
 }
 0x1107c283 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  pc = 0x1107c2e6; continue;
 }
 0x1107c28e => {
  { let v = 0x111770ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107c299); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107c2ab; continue; }
  pc = 0x1107c2a0; continue;
 }
 0x1107c2a0 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x4u32; cpu.ebx = v; }
  pc = 0x1107c2e6; continue;
 }
 0x1107c2ab => {
  { let v = 0x111770e0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107c2b6); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107c2c8; continue; }
  pc = 0x1107c2bd; continue;
 }
 0x1107c2bd => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = 0x40u32; cpu.ebx = v; }
  pc = 0x1107c2e6; continue;
 }
 0x1107c2c8 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x11176fa8u32; cpu.push(v); }
  { let v = 0x11177120u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  cpu.push(0x1107c2df); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c2e6; continue;
 }
 0x1107c2e6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x114u32.wrapping_add(cpu.ebp))); }
  if (cpu.sf == cpu.of) { pc = 0x1107c389; continue; }
  pc = 0x1107c2f2; continue;
 }
 0x1107c2f2 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107c330; continue; }
  pc = 0x1107c2fa; continue;
 }
 0x1107c2fa => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196afcu32); cpu.push(0x1107c30b); cpu.call(t);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffeu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107c329); f_110de6f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107c37a; continue; }
  pc = 0x1107c330; continue;
 }
 0x1107c330 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1107c351; continue; }
  pc = 0x1107c337; continue;
 }
 0x1107c337 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1107c36a; continue; }
  pc = 0x1107c33a; continue;
 }
 0x1107c33a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x178u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x178u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) | (cpu.ebx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107c36a; continue;
 }
 0x1107c351 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = !(cpu.ecx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x178u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x178u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8) & (cpu.ecx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107c36a; continue;
 }
 0x1107c36a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107c37a; continue; }
  pc = 0x1107c372; continue;
 }
 0x1107c372 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107c389; continue; }
  pc = 0x1107c37a; continue;
 }
 0x1107c37a => {
  { let v: u32 = cpu.r32(0x114u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107c2f2; continue; }
  pc = 0x1107c389; continue;
 }
 0x1107c389 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107c3a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107c3a0); }
 let mut pc: u32 = 0x1107c3a0;
 loop { match pc {
 0x1107c3a0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107c3e1; continue; }
  pc = 0x1107c3b4; continue;
 }
 0x1107c3b4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107c3e1; continue; }
  pc = 0x1107c3c0; continue;
 }
 0x1107c3c0 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107c3d3; continue; }
  pc = 0x1107c3c4; continue;
 }
 0x1107c3c4 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107c3d0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107c3d3; continue;
 }
 0x1107c3d3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107c3db); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c3f9; continue;
 }
 0x1107c3e1 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107c3ee); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c3f9; continue;
 }
 0x1107c3f9 => {
  { let v: u32 = 0x2u32; cpu.edi = v; }
  { let v: u32 = 0x48u32; cpu.ebp = v; }
  pc = 0x1107c403; continue;
 }
 0x1107c403 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1107c40e; continue; }
  pc = 0x1107c40a; continue;
 }
 0x1107c40a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107c411; continue;
 }
 0x1107c40e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x1107c411; continue;
 }
 0x1107c411 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1107c474; continue; }
  pc = 0x1107c415; continue;
 }
 0x1107c415 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107c44b; continue; }
  pc = 0x1107c419; continue;
 }
 0x1107c419 => {
  { cpu.sub32(cpu.ebp, 0x24u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107c44b; continue; }
  pc = 0x1107c41e; continue;
 }
 0x1107c41e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1107c44b; continue; }
  pc = 0x1107c425; continue;
 }
 0x1107c425 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107c42d; continue; }
  pc = 0x1107c429; continue;
 }
 0x1107c429 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107c43d; continue; }
  pc = 0x1107c42d; continue;
 }
 0x1107c42d => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107c43a); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107c43d; continue;
 }
 0x1107c43d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x1107c449); f_1109d800(cpu);
  pc = 0x1107c45f; continue;
 }
 0x1107c44b => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107c457); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x1107c45f; continue;
 }
 0x1107c45f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x1107c46e); f_1107bfd0(cpu);
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x24u32); cpu.ebp = v; }
  pc = 0x1107c403; continue;
 }
 0x1107c474 => {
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
pub fn f_1107c480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107c480); }
 let mut pc: u32 = 0x1107c480;
 loop { match pc {
 0x1107c480 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107c4de; continue; }
  pc = 0x1107c4b6; continue;
 }
 0x1107c4b6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x1107c4de; continue; }
  pc = 0x1107c4bd; continue;
 }
 0x1107c4bd => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x1107c4d0; continue; }
  pc = 0x1107c4c1; continue;
 }
 0x1107c4c1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107c4cd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107c4d0; continue;
 }
 0x1107c4d0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107c4d8); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c4f5; continue;
 }
 0x1107c4de => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107c4ea); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c4f5; continue;
 }
 0x1107c4f5 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107c527; continue; }
  pc = 0x1107c4fc; continue;
 }
 0x1107c4fc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107c527; continue; }
  pc = 0x1107c504; continue;
 }
 0x1107c504 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107c518; continue; }
  pc = 0x1107c509; continue;
 }
 0x1107c509 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107c515); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107c518; continue;
 }
 0x1107c518 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107c523); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x1107c53c; continue;
 }
 0x1107c527 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107c534); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.ebp = v; }
  pc = 0x1107c53c; continue;
 }
 0x1107c53c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107c58e; continue; }
  pc = 0x1107c543; continue;
 }
 0x1107c543 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107c58e; continue; }
  pc = 0x1107c54b; continue;
 }
 0x1107c54b => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107c576; continue; }
  pc = 0x1107c550; continue;
 }
 0x1107c550 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107c565; continue; }
  pc = 0x1107c555; continue;
 }
 0x1107c555 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107c562); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107c565; continue;
 }
 0x1107c565 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x1107c570); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c58e; continue;
 }
 0x1107c576 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107c583); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c58e; continue;
 }
 0x1107c58e => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107c61e; continue; }
  pc = 0x1107c599; continue;
 }
 0x1107c599 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107c61e; continue; }
  pc = 0x1107c5a1; continue;
 }
 0x1107c5a1 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107c5dd; continue; }
  pc = 0x1107c5a6; continue;
 }
 0x1107c5a6 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107c5bb; continue; }
  pc = 0x1107c5ab; continue;
 }
 0x1107c5ab => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107c5b8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107c5bb; continue;
 }
 0x1107c5bb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x6cu32); cpu.ecx = v; }
  cpu.push(0x1107c5cb); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1107c606; continue;
 }
 0x1107c5dd => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107c5ea); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c606; continue;
 }
 0x1107c606 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c61e; continue;
 }
 0x1107c61e => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107c68b; continue; }
  pc = 0x1107c626; continue;
 }
 0x1107c626 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11196b08u32); cpu.push(0x1107c637); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107c673; continue; }
  pc = 0x1107c63e; continue;
 }
 0x1107c63e => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107c66a); f_1107b540(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107c673 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x11177150u32; cpu.push(v); }
  { let v = 0x11177144u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107c688); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1107c68b; continue;
 }
 0x1107c68b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107c6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107c6a0); }
 let mut pc: u32 = 0x1107c6a0;
 loop { match pc {
 0x1107c6a0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a6b7u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x50u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107c6d3); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1ccu32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107c6f6); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u8 = 0x1u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107c715; continue; }
  pc = 0x1107c706; continue;
 }
 0x1107c706 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107c70d); f_1102a360(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c71b; continue;
 }
 0x1107c715 => {
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  pc = 0x1107c71b; continue;
 }
 0x1107c71b => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x1107c744; continue; }
  pc = 0x1107c72b; continue;
 }
 0x1107c72b => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107c744; continue; }
  pc = 0x1107c731; continue;
 }
 0x1107c731 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1107c739); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107c740); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107c759; continue;
 }
 0x1107c744 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107c751); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x1107c759; continue;
 }
 0x1107c759 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x1107c77e; continue; }
  pc = 0x1107c75d; continue;
 }
 0x1107c75d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107c769); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1107c821; continue;
 }
 0x1107c77e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1107c7d7; continue; }
  pc = 0x1107c786; continue;
 }
 0x1107c786 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1107c821; continue; }
  pc = 0x1107c78e; continue;
 }
 0x1107c78e => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107c797); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1107c7d7; continue; }
  pc = 0x1107c7a1; continue;
 }
 0x1107c7a1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1107c7d7; continue; }
  pc = 0x1107c7aa; continue;
 }
 0x1107c7aa => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1107c7c8; continue; }
  pc = 0x1107c7b6; continue;
 }
 0x1107c7b6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107c7b6; continue; }
  pc = 0x1107c7c8; continue;
 }
 0x1107c7c8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1107c821; continue;
 }
 0x1107c7d7 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  cpu.push(0x1107c7f3); f_11116d20(cpu);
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
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1107c821; continue;
 }
 0x1107c821 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107c843; continue; }
  pc = 0x1107c828; continue;
 }
 0x1107c828 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107c843; continue; }
  pc = 0x1107c82e; continue;
 }
 0x1107c82e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1107c836); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107c83d); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c85b; continue;
 }
 0x1107c843 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107c850); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c85b; continue;
 }
 0x1107c85b => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107c8a8; continue; }
  pc = 0x1107c862; continue;
 }
 0x1107c862 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107c8a8; continue; }
  pc = 0x1107c86a; continue;
 }
 0x1107c86a => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107c884; continue; }
  pc = 0x1107c86f; continue;
 }
 0x1107c86f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x1107c877); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107c87e); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1107c89c; continue;
 }
 0x1107c884 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107c891); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c89c; continue;
 }
 0x1107c89c => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107c8a8); f_1106b1e0(cpu);
  pc = 0x1107c8a8; continue;
 }
 0x1107c8a8 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107c8ea; continue; }
  pc = 0x1107c8af; continue;
 }
 0x1107c8af => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107c8ea; continue; }
  pc = 0x1107c8b7; continue;
 }
 0x1107c8b7 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107c8cd; continue; }
  pc = 0x1107c8bc; continue;
 }
 0x1107c8bc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x1107c8c4); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107c8cb); f_1109d800(cpu);
  pc = 0x1107c8e2; continue;
 }
 0x1107c8cd => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107c8da); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x1107c8e2; continue;
 }
 0x1107c8e2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107c8ea); f_11075300(cpu);
  pc = 0x1107c8ea; continue;
 }
 0x1107c8ea => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107c927; continue; }
  pc = 0x1107c8f1; continue;
 }
 0x1107c8f1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107c927; continue; }
  pc = 0x1107c8f9; continue;
 }
 0x1107c8f9 => {
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107c90f; continue; }
  pc = 0x1107c8fe; continue;
 }
 0x1107c8fe => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x1107c906); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107c90d); f_1109daa0(cpu);
  pc = 0x1107c921; continue;
 }
 0x1107c90f => {
  { let v = 0x5u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107c91c); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107c921; continue;
 }
 0x1107c921 => {
  { let v: u32 = cpu.eax; cpu.w32(0x18cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x1107c927; continue;
 }
 0x1107c927 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107c9b4; continue; }
  pc = 0x1107c932; continue;
 }
 0x1107c932 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107c9b4; continue; }
  pc = 0x1107c93a; continue;
 }
 0x1107c93a => {
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107c984; continue; }
  pc = 0x1107c93f; continue;
 }
 0x1107c93f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x6u32; cpu.push(v); }
  cpu.push(0x1107c947); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107c94e); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115324cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1107c9b4; continue; }
  pc = 0x1107c95f; continue;
 }
 0x1107c95f => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1107c966); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x2u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107c99e; continue; }
  pc = 0x1107c976; continue;
 }
 0x1107c976 => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107c982); f_110a01f0(cpu);
  pc = 0x1107c9a0; continue;
 }
 0x1107c984 => {
  { let v = 0x6u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107c991); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c95f; continue;
 }
 0x1107c99e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107c9a0; continue;
 }
 0x1107c9a0 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x74u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107c9b4); f_110a26b0(cpu);
  pc = 0x1107c9b4; continue;
 }
 0x1107c9b4 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107cac1; continue; }
  pc = 0x1107c9bf; continue;
 }
 0x1107c9bf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107cac1; continue; }
  pc = 0x1107c9cb; continue;
 }
 0x1107c9cb => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107ca24; continue; }
  pc = 0x1107c9d0; continue;
 }
 0x1107c9d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x7u32; cpu.push(v); }
  cpu.push(0x1107c9d8); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107c9df); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115324cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1107cac1; continue; }
  pc = 0x1107c9f4; continue;
 }
 0x1107c9f4 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107c9fd); f_11076860(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1107ca04); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x3u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107ca3e; continue; }
  pc = 0x1107ca14; continue;
 }
 0x1107ca14 => {
  { let v = 0x11194608u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107ca20); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1107ca40; continue;
 }
 0x1107ca24 => {
  { let v = 0x7u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107ca31); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107c9f4; continue;
 }
 0x1107ca3e => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1107ca40; continue;
 }
 0x1107ca40 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107ca87; continue; }
  pc = 0x1107ca4c; continue;
 }
 0x1107ca4c => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x1107ca53); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u8 = 0x4u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107ca74; continue; }
  pc = 0x1107ca65; continue;
 }
 0x1107ca65 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1107ca72); f_11028fc0(cpu);
  pc = 0x1107ca76; continue;
 }
 0x1107ca74 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1107ca76; continue;
 }
 0x1107ca76 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1107ca87); f_11028600(cpu);
  pc = 0x1107ca87; continue;
 }
 0x1107ca87 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107ca95); f_11077fa0(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  cpu.push(0x1107caa7); f_110287d0(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107cab5); f_11006f10(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107cac1); f_110a26b0(cpu);
  pc = 0x1107cac1; continue;
 }
 0x1107cac1 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107cb6e; continue; }
  pc = 0x1107cacc; continue;
 }
 0x1107cacc => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x7u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107cb6e; continue; }
  pc = 0x1107cad6; continue;
 }
 0x1107cad6 => {
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1107cadf); f_11009460(cpu);
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115324cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1107cb6e; continue; }
  pc = 0x1107caf0; continue;
 }
 0x1107caf0 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107cb0c; continue; }
  pc = 0x1107caf7; continue;
 }
 0x1107caf7 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x8u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107cb0c; continue; }
  pc = 0x1107cafd; continue;
 }
 0x1107cafd => {
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1107cb06); f_11009460(cpu);
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1107cb14; continue;
 }
 0x1107cb0c => {
  { let v: u32 = 0x0u32; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107cb14; continue;
 }
 0x1107cb14 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1107cb1b); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x6u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107cb3b; continue; }
  pc = 0x1107cb2b; continue;
 }
 0x1107cb2b => {
  { let v = 0x11193c00u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107cb37); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107cb3d; continue;
 }
 0x1107cb3b => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1107cb3d; continue;
 }
 0x1107cb3d => {
  { let v = cpu.rf32(0x70u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u8 = 0x0u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1107cb5f; continue; }
  pc = 0x1107cb53; continue;
 }
 0x1107cb53 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107cb5f); f_11078870(cpu);
  pc = 0x1107cb5f; continue;
 }
 0x1107cb5f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107cb6e); f_110a26b0(cpu);
  pc = 0x1107cb6e; continue;
 }
 0x1107cb6e => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1107cb75); f_110093f0(cpu);
  { cpu.sub32(cpu.eax, 0x9u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107cba6; continue; }
  pc = 0x1107cb7a; continue;
 }
 0x1107cb7a => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1107cb88); f_11009d70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x1107cba6); f_1100ba10(cpu);
  pc = 0x1107cba6; continue;
 }
 0x1107cba6 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x1107cbb4); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196b08u32); cpu.push(0x1107cbcd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107cc0e; continue; }
  pc = 0x1107cbd4; continue;
 }
 0x1107cbd4 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107cbfb); f_1107b540(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107cc22; continue; }
  pc = 0x1107cbff; continue;
 }
 0x1107cbff => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1107cc22; continue; }
  pc = 0x1107cc03; continue;
 }
 0x1107cc03 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x1107cc0c); cpu.call(t);
  pc = 0x1107cc22; continue;
 }
 0x1107cc0e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x11177150u32; cpu.push(v); }
  { let v = 0x11177164u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107cc1f); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1107cc22; continue;
 }
 0x1107cc22 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107cc33); f_11001840(cpu);
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x5cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107cc50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107cc50); }
 let mut pc: u32 = 0x1107cc50;
 loop { match pc {
 0x1107cc50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a6f6u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x3cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107cc89); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x1107ccb8; continue; }
  pc = 0x1107cca1; continue;
 }
 0x1107cca1 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107ccb8; continue; }
  pc = 0x1107cca7; continue;
 }
 0x1107cca7 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1107ccaf); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107ccb6); f_1109d800(cpu);
  pc = 0x1107cccd; continue;
 }
 0x1107ccb8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107ccc5); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x1107cccd; continue;
 }
 0x1107cccd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11196b08u32); cpu.push(0x1107ccde); cpu.call(t);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107cd26; continue; }
  pc = 0x1107ccec; continue;
 }
 0x1107ccec => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107cd26; continue; }
  pc = 0x1107ccf4; continue;
 }
 0x1107ccf4 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107cd0e; continue; }
  pc = 0x1107ccf9; continue;
 }
 0x1107ccf9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1107cd01); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107cd08); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1107cd26; continue;
 }
 0x1107cd0e => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107cd1b); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107cd26; continue;
 }
 0x1107cd26 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x1107ce72; continue; }
  pc = 0x1107cd31; continue;
 }
 0x1107cd31 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107ce72; continue; }
  pc = 0x1107cd3d; continue;
 }
 0x1107cd3d => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107cd55; continue; }
  pc = 0x1107cd42; continue;
 }
 0x1107cd42 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x1107cd4a); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107cd51); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107cd6a; continue;
 }
 0x1107cd55 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107cd62); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x1107cd6a; continue;
 }
 0x1107cd6a => {
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if !cpu.zf { pc = 0x1107cd88; continue; }
  pc = 0x1107cd6e; continue;
 }
 0x1107cd6e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107cd7a); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1107ce6b; continue;
 }
 0x1107cd88 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x1107cddb; continue; }
  pc = 0x1107cd90; continue;
 }
 0x1107cd90 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107cdac); f_11116d20(cpu);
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
  pc = 0x1107ce72; continue;
 }
 0x1107cddb => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1107ce72; continue; }
  pc = 0x1107cde3; continue;
 }
 0x1107cde3 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107cdec); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1107ce2c; continue; }
  pc = 0x1107cdf6; continue;
 }
 0x1107cdf6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1107ce2c; continue; }
  pc = 0x1107cdff; continue;
 }
 0x1107cdff => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1107ce1d; continue; }
  pc = 0x1107ce0b; continue;
 }
 0x1107ce0b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107ce0b; continue; }
  pc = 0x1107ce1d; continue;
 }
 0x1107ce1d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1107ce72; continue;
 }
 0x1107ce2c => {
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
  cpu.push(0x1107ce48); f_11116d20(cpu);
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
  pc = 0x1107ce6b; continue;
 }
 0x1107ce6b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1107ce72; continue;
 }
 0x1107ce72 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107d03f; continue; }
  pc = 0x1107ce7e; continue;
 }
 0x1107ce7e => {
  { let v: u32 = cpu.r32(0xf0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xf4u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107ce9e; continue;
 }
 0x1107ce9e => {
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107d03f; continue; }
  pc = 0x1107ceaa; continue;
 }
 0x1107ceaa => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3ffu32); }
  if cpu.zf { pc = 0x1107d022; continue; }
  pc = 0x1107cebc; continue;
 }
 0x1107cebc => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1107cec8; continue; }
  pc = 0x1107cec0; continue;
 }
 0x1107cec0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1107ced9; continue; }
  pc = 0x1107cec8; continue;
 }
 0x1107cec8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107ced6); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107ced9; continue;
 }
 0x1107ced9 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xa4u32.wrapping_add(cpu.eax)), cpu.ecx); }
  if !cpu.zf { pc = 0x1107d01e; continue; }
  pc = 0x1107cf04; continue;
 }
 0x1107cf04 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107cf4b; continue; }
  pc = 0x1107cf0c; continue;
 }
 0x1107cf0c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107cf4b; continue; }
  pc = 0x1107cf13; continue;
 }
 0x1107cf13 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  pc = 0x1107cf1a; continue;
 }
 0x1107cf1a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1107cf3e; continue; }
  pc = 0x1107cf22; continue;
 }
 0x1107cf22 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1107cf3a; continue; }
  pc = 0x1107cf26; continue;
 }
 0x1107cf26 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x1107cf3e; continue; }
  pc = 0x1107cf30; continue;
 }
 0x1107cf30 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107cf1a; continue; }
  pc = 0x1107cf3a; continue;
 }
 0x1107cf3a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107cf43; continue;
 }
 0x1107cf3e => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1107cf43; continue;
 }
 0x1107cf43 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107d01e; continue; }
  pc = 0x1107cf4b; continue;
 }
 0x1107cf4b => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1107d00f; continue; }
  pc = 0x1107cf60; continue;
 }
 0x1107cf60 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1107cf67); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x1u8; cpu.w8(0x54u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107cf87; continue; }
  pc = 0x1107cf77; continue;
 }
 0x1107cf77 => {
  { let v = 0x11193c00u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107cf83); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107cf89; continue;
 }
 0x1107cf87 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1107cf89; continue;
 }
 0x1107cf89 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x54u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107cfd0; continue; }
  pc = 0x1107cf95; continue;
 }
 0x1107cf95 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x1107cf9c); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u8 = 0x2u8; cpu.w8(0x54u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107cfbf; continue; }
  pc = 0x1107cfae; continue;
 }
 0x1107cfae => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1107cfbb); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x1107cfc1; continue;
 }
 0x1107cfbf => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x1107cfc1; continue;
 }
 0x1107cfc1 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = 0x0u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1107cfd0); f_11028600(cpu);
  pc = 0x1107cfd0; continue;
 }
 0x1107cfd0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107cfda); f_11077fa0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x3u8; cpu.w8(0x58u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107cfec); f_110287d0(cpu);
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x54u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107cffa); f_11006f10(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107d003); f_11078870(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1107d00f); f_110a26b0(cpu);
  pc = 0x1107d00f; continue;
 }
 0x1107d00f => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1107d01e); f_11012640(cpu);
  pc = 0x1107d01e; continue;
 }
 0x1107d01e => {
  { let v: u32 = cpu.dec32(cpu.r32(0x5cu32.wrapping_add(cpu.esp))); cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107d022; continue;
 }
 0x1107d022 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1107ce9e; continue; }
  pc = 0x1107d03f; continue;
 }
 0x1107d03f => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107d050); f_11001840(cpu);
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107d070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107d070); }
 let mut pc: u32 = 0x1107d070;
 loop { match pc {
 0x1107d070 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.eax)), 0x3ffu32); }
  if cpu.zf { pc = 0x1107d084; continue; }
  pc = 0x1107d07f; continue;
 }
 0x1107d07f => {
  cpu.push(0x1107d084); f_1107b6e0(cpu);
  pc = 0x1107d084; continue;
 }
 0x1107d084 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107d090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107d090); }
 let mut pc: u32 = 0x1107d090;
 loop { match pc {
 0x1107d090 => {
  { let v: u32 = 0x1u32; cpu.w32(0x16cu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107d0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107d0a0); }
 let mut pc: u32 = 0x1107d0a0;
 loop { match pc {
 0x1107d0a0 => {
  { let v: u32 = 0x0u32; cpu.w32(0x16cu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107d0b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107d0b0); }
 let mut pc: u32 = 0x1107d0b0;
 loop { match pc {
 0x1107d0b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x1107d0f3; continue; }
  pc = 0x1107d0c5; continue;
 }
 0x1107d0c5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107d0f3; continue; }
  pc = 0x1107d0cc; continue;
 }
 0x1107d0cc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107d0df; continue; }
  pc = 0x1107d0d0; continue;
 }
 0x1107d0d0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107d0dc); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107d0df; continue;
 }
 0x1107d0df => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107d0e7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0xacu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107d0f3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107d0ff); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xacu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107d120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107d120); }
 let mut pc: u32 = 0x1107d120;
 loop { match pc {
 0x1107d120 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x2u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107d140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107d140); }
 let mut pc: u32 = 0x1107d140;
 loop { match pc {
 0x1107d140 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107d178; continue; }
  pc = 0x1107d170; continue;
 }
 0x1107d170 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107d182; continue; }
  pc = 0x1107d178; continue;
 }
 0x1107d178 => {
  { let v: u32 = 0x42480000u32; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107d195; continue;
 }
 0x1107d182 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1107d18a); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107d191); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x40u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1107d195; continue;
 }
 0x1107d195 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107d242; continue; }
  pc = 0x1107d1a0; continue;
 }
 0x1107d1a0 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107d242; continue; }
  pc = 0x1107d1aa; continue;
 }
 0x1107d1aa => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1107d1b3); f_11009d00(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x1107d21b; continue; }
  pc = 0x1107d1c6; continue;
 }
 0x1107d1c6 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107d1e1); f_11116d20(cpu);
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x1107d214); f_11088b50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1107d247; continue;
 }
 0x1107d21b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107d226); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  cpu.push(0x1107d23b); f_11088b50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1107d247; continue;
 }
 0x1107d242 => {
  { let v: u32 = 0x3u32; cpu.ebx = v; }
  pc = 0x1107d247; continue;
 }
 0x1107d247 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107d3a5; continue; }
  pc = 0x1107d252; continue;
 }
 0x1107d252 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107d3a5; continue; }
  pc = 0x1107d25e; continue;
 }
 0x1107d25e => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107d289; continue; }
  pc = 0x1107d263; continue;
 }
 0x1107d263 => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x1107d270); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107d277); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1107d2b2; continue;
 }
 0x1107d289 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107d296); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107d2b2; continue;
 }
 0x1107d2b2 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107d2d3); f_11008400(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1107d304; continue; }
  pc = 0x1107d2e0; continue;
 }
 0x1107d2e0 => {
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
  pc = 0x1107d304; continue;
 }
 0x1107d304 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x1107d306; continue;
 }
 0x1107d306 => {
  { let v = cpu.rf32(0xb0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1107d342); f_11139dc4(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1107d39b); f_11077bc0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107d3a5 => {
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107d306; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107d3e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107d3e0); }
 let mut pc: u32 = 0x1107d3e0;
 loop { match pc {
 0x1107d3e0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a726u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107d435; continue; }
  pc = 0x1107d40c; continue;
 }
 0x1107d40c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107d435; continue; }
  pc = 0x1107d418; continue;
 }
 0x1107d418 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107d42b; continue; }
  pc = 0x1107d41c; continue;
 }
 0x1107d41c => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107d428); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107d42b; continue;
 }
 0x1107d42b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107d433); f_1109db90(cpu);
  pc = 0x1107d44b; continue;
 }
 0x1107d435 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107d442); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107d44b; continue;
 }
 0x1107d44b => {
  { let v: u32 = cpu.r32(0x111a54a0u32); cpu.eax = v; }
  { let a = cpu.st(0); let b = cpu.rf32(0x1cu32.wrapping_add(cpu.eax)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x1107d62c; continue; }
  pc = 0x1107d45e; continue;
 }
 0x1107d45e => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x1107d469; continue; }
  pc = 0x1107d465; continue;
 }
 0x1107d465 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107d46c; continue;
 }
 0x1107d469 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1107d46c; continue;
 }
 0x1107d46c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107d479); f_1109e800(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107d4dd; continue; }
  pc = 0x1107d48a; continue;
 }
 0x1107d48a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x1107d4be; continue; }
  pc = 0x1107d491; continue;
 }
 0x1107d491 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107d4be; continue; }
  pc = 0x1107d49d; continue;
 }
 0x1107d49d => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107d4b1; continue; }
  pc = 0x1107d4a1; continue;
 }
 0x1107d4a1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107d4ae); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107d4b1; continue;
 }
 0x1107d4b1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107d4bc); f_1109d580(cpu);
  pc = 0x1107d4d3; continue;
 }
 0x1107d4be => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107d4cb); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x1107d4d3; continue;
 }
 0x1107d4d3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1107d4db); f_110a0c90(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x1107d4dd; continue;
 }
 0x1107d4dd => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107d621; continue; }
  pc = 0x1107d4f2; continue;
 }
 0x1107d4f2 => {
  { let v: u32 = 0x3u32; cpu.edi = v; }
  { let v: u32 = 0x6cu32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1107d4ff; continue;
 }
 0x1107d4ff => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107d53e; continue; }
  pc = 0x1107d506; continue;
 }
 0x1107d506 => {
  { cpu.sub32(cpu.edi, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107d53e; continue; }
  pc = 0x1107d50b; continue;
 }
 0x1107d50b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1107d53e; continue; }
  pc = 0x1107d512; continue;
 }
 0x1107d512 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107d51a; continue; }
  pc = 0x1107d516; continue;
 }
 0x1107d516 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107d52a; continue; }
  pc = 0x1107d51a; continue;
 }
 0x1107d51a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107d527); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107d52a; continue;
 }
 0x1107d52a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x1107d53a); f_1109d580(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107d552; continue;
 }
 0x1107d53e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107d54a); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x1107d552; continue;
 }
 0x1107d552 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107d589; continue; }
  pc = 0x1107d559; continue;
 }
 0x1107d559 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x1107d560); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1107d573; continue; }
  pc = 0x1107d569; continue;
 }
 0x1107d569 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107d575; continue;
 }
 0x1107d573 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107d575; continue;
 }
 0x1107d575 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1107d589); f_11028600(cpu);
  pc = 0x1107d589; continue;
 }
 0x1107d589 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107d593); f_1109d270(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1107d5ac; continue; }
  pc = 0x1107d5a3; continue;
 }
 0x1107d5a3 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107d5ac); f_11028600(cpu);
  pc = 0x1107d5ac; continue;
 }
 0x1107d5ac => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x1107d5c0; continue; }
  pc = 0x1107d5b6; continue;
 }
 0x1107d5b6 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107d5c0); f_11028600(cpu);
  pc = 0x1107d5c0; continue;
 }
 0x1107d5c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x1107d5d5); f_11028e20(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107d5f5; continue; }
  pc = 0x1107d5e8; continue;
 }
 0x1107d5e8 => {
  cpu.push(0x1107d5ed); f_11006d80(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107d5f5; continue;
 }
 0x1107d5f5 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107d606); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x24u32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107d4ff; continue; }
  pc = 0x1107d621; continue;
 }
 0x1107d621 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1107d62b); f_110a21f0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1107d62c; continue;
 }
 0x1107d62c => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x38u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107d640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107d640); }
 let mut pc: u32 = 0x1107d640;
 loop { match pc {
 0x1107d640 => {
  { let v: u32 = cpu.r32(0x111a53f0u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1107d79b; continue; }
  pc = 0x1107d658; continue;
 }
 0x1107d658 => {
  { let v = cpu.rf32(0xa0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x9cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.rf32(0x98u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x1107d68d); f_110768b0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = 0x11177178u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x1107d699); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196ac0u32); cpu.push(0x1107d6b6); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0) - cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(3); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(4); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(4); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(5); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.set_st(4, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(3) / cpu.st(0); cpu.set_st(3, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf32(0x1a4u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x8u32.wrapping_add(cpu.edi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x1107d794); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x1107d79b); cpu.call(t);
  pc = 0x1107d79b; continue;
 }
 0x1107d79b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107d7b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107d7b0); }
 let mut pc: u32 = 0x1107d7b0;
 loop { match pc {
 0x1107d7b0 => {
  { let v: u32 = 0x1u32; cpu.w32(0xa4u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107d7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107d7c0); }
 let mut pc: u32 = 0x1107d7c0;
 loop { match pc {
 0x1107d7c0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a740u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107d7f5); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107d813); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x1107d863; continue; }
  pc = 0x1107d838; continue;
 }
 0x1107d838 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107d863; continue; }
  pc = 0x1107d844; continue;
 }
 0x1107d844 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107d857; continue; }
  pc = 0x1107d848; continue;
 }
 0x1107d848 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107d854); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107d857; continue;
 }
 0x1107d857 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107d85f); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107d878; continue;
 }
 0x1107d863 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107d870); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x1107d878; continue;
 }
 0x1107d878 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x1107d89d; continue; }
  pc = 0x1107d87c; continue;
 }
 0x1107d87c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107d888); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1107d98d; continue;
 }
 0x1107d89d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x1107d8f0; continue; }
  pc = 0x1107d8a5; continue;
 }
 0x1107d8a5 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107d8c1); f_11116d20(cpu);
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
  pc = 0x1107d987; continue;
 }
 0x1107d8f0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x1107d98d; continue; }
  pc = 0x1107d8f8; continue;
 }
 0x1107d8f8 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107d901); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x1107d941; continue; }
  pc = 0x1107d90b; continue;
 }
 0x1107d90b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1107d941; continue; }
  pc = 0x1107d914; continue;
 }
 0x1107d914 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1107d932; continue; }
  pc = 0x1107d920; continue;
 }
 0x1107d920 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107d920; continue; }
  pc = 0x1107d932; continue;
 }
 0x1107d932 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1107d98b; continue;
 }
 0x1107d941 => {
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
  cpu.push(0x1107d95d); f_11116d20(cpu);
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
  pc = 0x1107d987; continue;
 }
 0x1107d987 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x1107d98b; continue;
 }
 0x1107d98b => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1107d98d; continue;
 }
 0x1107d98d => {
  { let v: u32 = 0x80u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x1107da11; continue; }
  pc = 0x1107d9be; continue;
 }
 0x1107d9be => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107da11; continue; }
  pc = 0x1107d9c6; continue;
 }
 0x1107d9c6 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107d9dc; continue; }
  pc = 0x1107d9cb; continue;
 }
 0x1107d9cb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1107d9d3); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107d9da); f_1109d800(cpu);
  pc = 0x1107d9f1; continue;
 }
 0x1107d9dc => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107d9e9); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x1107d9f1; continue;
 }
 0x1107d9f1 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107d9fb); f_110022a0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1107da11); f_11077410(cpu);
  pc = 0x1107da11; continue;
 }
 0x1107da11 => {
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x3cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107da23); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107da49); f_110019e0(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1107da68); f_11135f10(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x28u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u8 = 0x0u8; cpu.w8(0x3cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107da81; continue; }
  pc = 0x1107da78; continue;
 }
 0x1107da78 => {
  cpu.push(0x1107da7d); f_11006d80(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107da81; continue;
 }
 0x1107da81 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x1107da96; continue; }
  pc = 0x1107da91; continue;
 }
 0x1107da91 => {
  cpu.push(0x1107da96); f_11006d80(cpu);
  pc = 0x1107da96; continue;
 }
 0x1107da96 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107dab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107dab0); }
 let mut pc: u32 = 0x1107dab0;
 loop { match pc {
 0x1107dab0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x11196aa4u32); cpu.push(0x1107dac5); cpu.call(t);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107dade; continue; }
  pc = 0x1107dad0; continue;
 }
 0x1107dad0 => {
  { let v = 0x111771d4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107dadb); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107dade; continue;
 }
 0x1107dade => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107db0e; continue; }
  pc = 0x1107dae5; continue;
 }
 0x1107dae5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107db0e; continue; }
  pc = 0x1107daed; continue;
 }
 0x1107daed => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107db02; continue; }
  pc = 0x1107daf2; continue;
 }
 0x1107daf2 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107daff); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107db02; continue;
 }
 0x1107db02 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107db0a); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1107db23; continue;
 }
 0x1107db0e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107db1b); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  pc = 0x1107db23; continue;
 }
 0x1107db23 => {
  { let v = 0x111771c8u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107db2e); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107dc84; continue; }
  pc = 0x1107db39; continue;
 }
 0x1107db39 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107db71; continue; }
  pc = 0x1107db45; continue;
 }
 0x1107db45 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107db71; continue; }
  pc = 0x1107db4c; continue;
 }
 0x1107db4c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107db60; continue; }
  pc = 0x1107db50; continue;
 }
 0x1107db50 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107db5d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107db60; continue;
 }
 0x1107db60 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107db6b); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1107db88; continue;
 }
 0x1107db71 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107db7d); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107db88; continue;
 }
 0x1107db88 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107dbbc; continue; }
  pc = 0x1107db94; continue;
 }
 0x1107db94 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107dbbc; continue; }
  pc = 0x1107db9b; continue;
 }
 0x1107db9b => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107dbaf; continue; }
  pc = 0x1107db9f; continue;
 }
 0x1107db9f => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107dbac); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107dbaf; continue;
 }
 0x1107dbaf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x1107dbba); f_1109db90(cpu);
  pc = 0x1107dbd1; continue;
 }
 0x1107dbbc => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107dbc8); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107dbd1; continue;
 }
 0x1107dbd1 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153208u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0x7fffu32; cpu.esi = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1107dbf2; continue; }
  pc = 0x1107dbe7; continue;
 }
 0x1107dbe7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa4u32.wrapping_add(cpu.edx), v); }
  pc = 0x1107dc2a; continue;
 }
 0x1107dbf2 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107dc12; continue; }
  pc = 0x1107dc03; continue;
 }
 0x1107dc03 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xa4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107dc2a; continue;
 }
 0x1107dc12 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11154664u32); cpu.set_st(0, v); }
  cpu.push(0x1107dc21); f_11139dc4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1107dc2a; continue;
 }
 0x1107dc2a => {
  { let a = cpu.st(0); let b = cpu.rf32(0x11153208u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1107dc48; continue; }
  pc = 0x1107dc37; continue;
 }
 0x1107dc37 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.esi; cpu.w32(0xbcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107dc48 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107dc6a; continue; }
  pc = 0x1107dc55; continue;
 }
 0x1107dc55 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x0u32; cpu.w32(0xbcu32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107dc6a => {
  { let v = cpu.st(0) * cpu.rf32(0x11154664u32); cpu.set_st(0, v); }
  cpu.push(0x1107dc75); f_11139dc4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xbcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107dc84 => {
  { let v = 0x1116bef0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107dc8f); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107dde5; continue; }
  pc = 0x1107dc9a; continue;
 }
 0x1107dc9a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107dcd2; continue; }
  pc = 0x1107dca6; continue;
 }
 0x1107dca6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107dcd2; continue; }
  pc = 0x1107dcad; continue;
 }
 0x1107dcad => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107dcc1; continue; }
  pc = 0x1107dcb1; continue;
 }
 0x1107dcb1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107dcbe); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107dcc1; continue;
 }
 0x1107dcc1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107dccc); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1107dce9; continue;
 }
 0x1107dcd2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107dcde); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107dce9; continue;
 }
 0x1107dce9 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107dd1d; continue; }
  pc = 0x1107dcf5; continue;
 }
 0x1107dcf5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107dd1d; continue; }
  pc = 0x1107dcfc; continue;
 }
 0x1107dcfc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107dd10; continue; }
  pc = 0x1107dd00; continue;
 }
 0x1107dd00 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107dd0d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107dd10; continue;
 }
 0x1107dd10 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x1107dd1b); f_1109db90(cpu);
  pc = 0x1107dd32; continue;
 }
 0x1107dd1d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107dd29); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107dd32; continue;
 }
 0x1107dd32 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153318u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0x7fffu32; cpu.esi = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1107dd53; continue; }
  pc = 0x1107dd48; continue;
 }
 0x1107dd48 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa4u32.wrapping_add(cpu.edx), v); }
  pc = 0x1107dd8b; continue;
 }
 0x1107dd53 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107dd73; continue; }
  pc = 0x1107dd64; continue;
 }
 0x1107dd64 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xa4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107dd8b; continue;
 }
 0x1107dd73 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1115381cu32); cpu.set_st(0, v); }
  cpu.push(0x1107dd82); f_11139dc4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1107dd8b; continue;
 }
 0x1107dd8b => {
  { let a = cpu.st(0); let b = cpu.rf32(0x11153318u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1107dda9; continue; }
  pc = 0x1107dd98; continue;
 }
 0x1107dd98 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.esi; cpu.w32(0xbcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107dda9 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107ddcb; continue; }
  pc = 0x1107ddb6; continue;
 }
 0x1107ddb6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x0u32; cpu.w32(0xbcu32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107ddcb => {
  { let v = cpu.st(0) * cpu.rf32(0x1115381cu32); cpu.set_st(0, v); }
  cpu.push(0x1107ddd6); f_11139dc4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xbcu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107dde5 => {
  { let v = 0x111771bcu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107ddf0); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107dea0; continue; }
  pc = 0x1107ddfb; continue;
 }
 0x1107ddfb => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107de4f; continue; }
  pc = 0x1107de07; continue;
 }
 0x1107de07 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107de4f; continue; }
  pc = 0x1107de0e; continue;
 }
 0x1107de0e => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107de22; continue; }
  pc = 0x1107de12; continue;
 }
 0x1107de12 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107de1f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107de22; continue;
 }
 0x1107de22 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107de2d); f_1109db90(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x11154660u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1107de7e; continue; }
  pc = 0x1107de3a; continue;
 }
 0x1107de3a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x7fffu32; cpu.w32(0xa4u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107de4f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107de5b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1107de64; continue;
 }
 0x1107de64 => {
  { let v = cpu.st(0) * cpu.rf32(0x1115465cu32); cpu.set_st(0, v); }
  cpu.push(0x1107de6f); f_11139dc4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107de7e => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107de64; continue; }
  pc = 0x1107de8b; continue;
 }
 0x1107de8b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x0u32; cpu.w32(0xa4u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107dea0 => {
  { let v = 0x111771b4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107deab); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107df13; continue; }
  pc = 0x1107deb2; continue;
 }
 0x1107deb2 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107def3; continue; }
  pc = 0x1107debe; continue;
 }
 0x1107debe => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107def3; continue; }
  pc = 0x1107dec5; continue;
 }
 0x1107dec5 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107ded9; continue; }
  pc = 0x1107dec9; continue;
 }
 0x1107dec9 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107ded6); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107ded9; continue;
 }
 0x1107ded9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x24u32); cpu.ecx = v; }
  cpu.push(0x1107dee4); f_1109daa0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc4u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107def3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107deff); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107df13 => {
  { let v = 0x111771a8u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107df1e); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107dfd8; continue; }
  pc = 0x1107df29; continue;
 }
 0x1107df29 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107df5d; continue; }
  pc = 0x1107df35; continue;
 }
 0x1107df35 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107df5d; continue; }
  pc = 0x1107df3c; continue;
 }
 0x1107df3c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107df50; continue; }
  pc = 0x1107df40; continue;
 }
 0x1107df40 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107df4d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107df50; continue;
 }
 0x1107df50 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107df5b); f_1109db90(cpu);
  pc = 0x1107df72; continue;
 }
 0x1107df5d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107df69); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107df72; continue;
 }
 0x1107df72 => {
  { let v = cpu.st(0) + cpu.rf32(0x11153244u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153208u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1107df99; continue; }
  pc = 0x1107df89; continue;
 }
 0x1107df89 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = 0xffu8; cpu.w8(0x178u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107df99 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107dfba; continue; }
  pc = 0x1107dfaa; continue;
 }
 0x1107dfaa => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x178u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107dfba => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153208u32); cpu.set_st(0, v); }
  cpu.push(0x1107dfc9); f_11139dc4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x178u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107dfd8 => {
  { let v = 0x111771a0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107dfe3); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107e08d; continue; }
  pc = 0x1107dfee; continue;
 }
 0x1107dfee => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107e03f; continue; }
  pc = 0x1107dffa; continue;
 }
 0x1107dffa => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107e03f; continue; }
  pc = 0x1107e001; continue;
 }
 0x1107e001 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107e015; continue; }
  pc = 0x1107e005; continue;
 }
 0x1107e005 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107e012); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107e015; continue;
 }
 0x1107e015 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107e020); f_1109db90(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x11153208u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1107e06e; continue; }
  pc = 0x1107e02d; continue;
 }
 0x1107e02d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u8 = 0xffu8; cpu.w8(0x179u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e03f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107e04b); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1107e054; continue;
 }
 0x1107e054 => {
  { let v = cpu.st(0) * cpu.rf32(0x11153208u32); cpu.set_st(0, v); }
  cpu.push(0x1107e05f); f_11139dc4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x179u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e06e => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107e054; continue; }
  pc = 0x1107e07b; continue;
 }
 0x1107e07b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u8 = 0x0u8; cpu.w8(0x179u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e08d => {
  { let v = 0x11177194u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107e098); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107e152; continue; }
  pc = 0x1107e0a3; continue;
 }
 0x1107e0a3 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107e0d7; continue; }
  pc = 0x1107e0af; continue;
 }
 0x1107e0af => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107e0d7; continue; }
  pc = 0x1107e0b6; continue;
 }
 0x1107e0b6 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107e0ca; continue; }
  pc = 0x1107e0ba; continue;
 }
 0x1107e0ba => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107e0c7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107e0ca; continue;
 }
 0x1107e0ca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107e0d5); f_1109db90(cpu);
  pc = 0x1107e0ec; continue;
 }
 0x1107e0d7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107e0e3); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107e0ec; continue;
 }
 0x1107e0ec => {
  { let v = cpu.st(0) + cpu.rf32(0x11153244u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153208u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1107e113; continue; }
  pc = 0x1107e103; continue;
 }
 0x1107e103 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = 0xffu8; cpu.w8(0x17au32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e113 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107e134; continue; }
  pc = 0x1107e124; continue;
 }
 0x1107e124 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x17au32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e134 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153208u32); cpu.set_st(0, v); }
  cpu.push(0x1107e143); f_11139dc4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x17au32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e152 => {
  { let v = 0x11177188u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107e15d); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107e1de; continue; }
  pc = 0x1107e164; continue;
 }
 0x1107e164 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1107e1b5; continue; }
  pc = 0x1107e170; continue;
 }
 0x1107e170 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107e1b5; continue; }
  pc = 0x1107e177; continue;
 }
 0x1107e177 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107e18b; continue; }
  pc = 0x1107e17b; continue;
 }
 0x1107e17b => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107e188); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107e18b; continue;
 }
 0x1107e18b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x1107e196); f_1109db90(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x11153208u32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1107e1e4; continue; }
  pc = 0x1107e1a3; continue;
 }
 0x1107e1a3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u8 = 0xffu8; cpu.w8(0x17bu32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e1b5 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107e1c1); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1107e1ca; continue;
 }
 0x1107e1ca => {
  { let v = cpu.st(0) * cpu.rf32(0x11153208u32); cpu.set_st(0, v); }
  cpu.push(0x1107e1d5); f_11139dc4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x17bu32.wrapping_add(cpu.edx), v); }
  pc = 0x1107e1de; continue;
 }
 0x1107e1de => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e1e4 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107e1ca; continue; }
  pc = 0x1107e1f1; continue;
 }
 0x1107e1f1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u8 = 0x0u8; cpu.w8(0x17bu32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e210); }
 let mut pc: u32 = 0x1107e210;
 loop { match pc {
 0x1107e210 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107e289; continue; }
  pc = 0x1107e220; continue;
 }
 0x1107e220 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107e289; continue; }
  pc = 0x1107e227; continue;
 }
 0x1107e227 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107e25f; continue; }
  pc = 0x1107e22c; continue;
 }
 0x1107e22c => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107e241; continue; }
  pc = 0x1107e231; continue;
 }
 0x1107e231 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107e23e); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107e241; continue;
 }
 0x1107e241 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107e249); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107e259); f_11077770(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e25f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107e26c); f_110a18f0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107e283); f_11077770(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e289 => {
  { let v: u32 = 0x46800000u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107e29d); f_11077770(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e2b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e2b0); }
 let mut pc: u32 = 0x1107e2b0;
 loop { match pc {
 0x1107e2b0 => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107e2cc; continue; }
  pc = 0x1107e2ba; continue;
 }
 0x1107e2ba => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  pc = 0x1107e2be; continue;
 }
 0x1107e2be => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1107e2d1; continue; }
  pc = 0x1107e2c2; continue;
 }
 0x1107e2c2 => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107e2be; continue; }
  pc = 0x1107e2cc; continue;
 }
 0x1107e2cc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e2d1 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e2e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e2e0); }
 let mut pc: u32 = 0x1107e2e0;
 loop { match pc {
 0x1107e2e0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x78u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1107e325; continue; }
  pc = 0x1107e30a; continue;
 }
 0x1107e30a => {
  { let v = 0x1117721cu32; cpu.push(v); }
  { let v = 0x1117526cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107e31a); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1107e325 => {
  { cpu.sub32(cpu.edi, cpu.esi); }
  if !cpu.zf { pc = 0x1107e344; continue; }
  pc = 0x1107e329; continue;
 }
 0x1107e329 => {
  { let v = 0x11177200u32; cpu.push(v); }
  { let v = 0x1117526cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107e339); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x1107e344 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x64u32.wrapping_add(cpu.eax)); cpu.push(0x1107e34b); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x128u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1b0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x12cu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1107e372); f_1107e780(cpu);
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xb0u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107e389); f_110dda00(cpu);
  { let v: u32 = 0x64u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0xb0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107e39f); f_110ddbb0(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x70u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1107e3ae); f_110dd940(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x1107e3ce); cpu.call(t);
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x80u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x130u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x30u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.st(0); cpu.wf32(0x3cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x44u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.push(0x1107e451); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.push(0x1107e46b); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x78u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e480); }
 let mut pc: u32 = 0x1107e480;
 loop { match pc {
 0x1107e480 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107e61d; continue; }
  pc = 0x1107e494; continue;
 }
 0x1107e494 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x60u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x130u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x134u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x138u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x84u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x13cu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x140u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x144u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107e510; continue; }
  pc = 0x1107e4f8; continue;
 }
 0x1107e4f8 => {
  { let v: u32 = cpu.eax; cpu.w32(0x128u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x3ffu32; cpu.w32(0x1b0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1107e510 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x1107e535; continue; }
  pc = 0x1107e51f; continue;
 }
 0x1107e51f => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1107e531; continue; }
  pc = 0x1107e523; continue;
 }
 0x1107e523 => {
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107e51f; continue; }
  pc = 0x1107e52f; continue;
 }
 0x1107e52f => {
  pc = 0x1107e535; continue;
 }
 0x1107e531 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107e548; continue; }
  pc = 0x1107e535; continue;
 }
 0x1107e535 => {
  { let v = 0x11177230u32; cpu.push(v); }
  { let v = 0x111752a8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1107e545); f_11065d70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107e548; continue;
 }
 0x1107e548 => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  if cpu.zf { pc = 0x1107e576; continue; }
  pc = 0x1107e556; continue;
 }
 0x1107e556 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x1107e55e); f_1107e2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107e574; continue; }
  pc = 0x1107e562; continue;
 }
 0x1107e562 => {
  { let v: u32 = cpu.esi; cpu.w32(0x124u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1107e556; continue; }
  pc = 0x1107e574; continue;
 }
 0x1107e574 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1107e576; continue;
 }
 0x1107e576 => {
  { let v: u32 = cpu.edx; cpu.w32(0x120u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = 0xffffffbfu32; cpu.ebx = v; }
  if cpu.zf { pc = 0x1107e5a5; continue; }
  pc = 0x1107e58b; continue;
 }
 0x1107e58b => {
  { cpu.sub32(cpu.edi, cpu.edx); }
  { let v: u32 = cpu.edi; cpu.w32(0x120u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1107e5e7; continue; }
  pc = 0x1107e595; continue;
 }
 0x1107e595 => {
  { cpu.sub32(cpu.r32(0x124u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x1107e5e7; continue; }
  pc = 0x1107e59d; continue;
 }
 0x1107e59d => {
  { let v: u32 = cpu.edx; cpu.w32(0x124u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1107e5e7; continue;
 }
 0x1107e5a5 => {
  { cpu.sub32(cpu.edi, cpu.edx); }
  if cpu.zf { pc = 0x1107e5e7; continue; }
  pc = 0x1107e5a9; continue;
 }
 0x1107e5a9 => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.edi)); cpu.ebp = v; }
  { let v: u32 = 0x120u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { cpu.sub32(cpu.ebp, cpu.edx); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if cpu.zf { pc = 0x1107e5d3; continue; }
  pc = 0x1107e5bb; continue;
 }
 0x1107e5bb => {
  { let v: u32 = cpu.edi; cpu.w32(0x124u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = 0x120u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ebp, cpu.edx); }
  if !cpu.zf { pc = 0x1107e5bb; continue; }
  pc = 0x1107e5d3; continue;
 }
 0x1107e5d3 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x124u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax & cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.edi), v); }
  pc = 0x1107e5e7; continue;
 }
 0x1107e5e7 => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.sbb32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x128u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx & cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax & cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x124u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x3ffu32; cpu.w32(0x1b0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1107e61d; continue;
 }
 0x1107e61d => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e630); }
 let mut pc: u32 = 0x1107e630;
 loop { match pc {
 0x1107e630 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x64u32.wrapping_add(cpu.eax)); cpu.push(0x1107e635); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e640); }
 let mut pc: u32 = 0x1107e640;
 loop { match pc {
 0x1107e640 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107e68b; continue; }
  pc = 0x1107e655; continue;
 }
 0x1107e655 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107e68b; continue; }
  pc = 0x1107e65c; continue;
 }
 0x1107e65c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107e66f; continue; }
  pc = 0x1107e660; continue;
 }
 0x1107e660 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107e66c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107e66f; continue;
 }
 0x1107e66f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107e677); f_1109df30(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107e685; continue; }
  pc = 0x1107e67b; continue;
 }
 0x1107e67b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x60u32.wrapping_add(cpu.edx)); cpu.push(0x1107e685); cpu.call(t);
  pc = 0x1107e685; continue;
 }
 0x1107e685 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e68b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107e697); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e6a0); }
 let mut pc: u32 = 0x1107e6a0;
 loop { match pc {
 0x1107e6a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1107e6e5; continue; }
  pc = 0x1107e6c5; continue;
 }
 0x1107e6c5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x1107e6e5 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xb4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xb8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xb0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xc0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xc4u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xbcu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xccu32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xd0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xc8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e780); }
 let mut pc: u32 = 0x1107e780;
 loop { match pc {
 0x1107e780 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107e797; continue; }
  pc = 0x1107e78e; continue;
 }
 0x1107e78e => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1107e797; continue; }
  pc = 0x1107e792; continue;
 }
 0x1107e792 => {
  cpu.push(0x1107e797); f_1107e8a0(cpu);
  pc = 0x1107e797; continue;
 }
 0x1107e797 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1107e7b7; continue; }
  pc = 0x1107e79f; continue;
 }
 0x1107e79f => {
  { let v = 0x11177244u32; cpu.push(v); }
  { let v = 0x111752c4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107e7af); f_11065cf0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e7b7 => {
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1107e7f6; continue; }
  pc = 0x1107e7c5; continue;
 }
 0x1107e7c5 => {
  { let v: u32 = cpu.edi; cpu.w32(0x124u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x120u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107e878; continue; }
  pc = 0x1107e7e1; continue;
 }
 0x1107e7e1 => {
  { let v: u32 = cpu.edi; cpu.w32(0x124u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1107e7e1; continue; }
  pc = 0x1107e7f1; continue;
 }
 0x1107e7f1 => {
  pc = 0x1107e878; continue;
 }
 0x1107e7f6 => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.edi; cpu.ebp = v; }
  if cpu.zf { pc = 0x1107e828; continue; }
  pc = 0x1107e80a; continue;
 }
 0x1107e80a => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107e838; continue; }
  pc = 0x1107e80e; continue;
 }
 0x1107e80e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107e816); f_1107e2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107e838; continue; }
  pc = 0x1107e81a; continue;
 }
 0x1107e81a => {
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1107e80e; continue; }
  pc = 0x1107e826; continue;
 }
 0x1107e826 => {
  pc = 0x1107e838; continue;
 }
 0x1107e828 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107e838; continue; }
  pc = 0x1107e82c; continue;
 }
 0x1107e82c => {
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1107e82c; continue; }
  pc = 0x1107e838; continue;
 }
 0x1107e838 => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x120u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  if cpu.zf { pc = 0x1107e866; continue; }
  pc = 0x1107e84a; continue;
 }
 0x1107e84a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x124u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x120u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1107e84a; continue; }
  pc = 0x1107e866; continue;
 }
 0x1107e866 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x120u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x120u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x1107e878; continue;
 }
 0x1107e878 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x124u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x40u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e8a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e8a0); }
 let mut pc: u32 = 0x1107e8a0;
 loop { match pc {
 0x1107e8a0 => {
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if cpu.zf { pc = 0x1107e944; continue; }
  pc = 0x1107e8b1; continue;
 }
 0x1107e8b1 => {
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x1107e8f4; continue; }
  pc = 0x1107e8b5; continue;
 }
 0x1107e8b5 => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x120u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x1107e8cb; continue; }
  pc = 0x1107e8c3; continue;
 }
 0x1107e8c3 => {
  { let v: u32 = cpu.esi; cpu.w32(0x124u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107e8e5; continue;
 }
 0x1107e8cb => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1107e8e5; continue; }
  pc = 0x1107e8cf; continue;
 }
 0x1107e8cf => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x124u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x1107e8cf; continue; }
  pc = 0x1107e8e5; continue;
 }
 0x1107e8e5 => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.eax)) & 0xffffffbfu32; cpu.w32(0x160u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107e92a; continue;
 }
 0x1107e8f4 => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1107e90a; continue; }
  pc = 0x1107e8fe; continue;
 }
 0x1107e8fe => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1107e8fe; continue; }
  pc = 0x1107e90a; continue;
 }
 0x1107e90a => {
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x120u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x120u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x1107e92a; continue; }
  pc = 0x1107e924; continue;
 }
 0x1107e924 => {
  { let v: u32 = cpu.esi; cpu.w32(0x124u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107e92a; continue;
 }
 0x1107e92a => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x124u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0xbfu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.w32(0x120u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1107e944; continue;
 }
 0x1107e944 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e950); }
 let mut pc: u32 = 0x1107e950;
 loop { match pc {
 0x1107e950 => {
  cpu.push(0x1107e955); f_1107e8a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e960); }
 let mut pc: u32 = 0x1107e960;
 loop { match pc {
 0x1107e960 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107e9a9; continue; }
  pc = 0x1107e975; continue;
 }
 0x1107e975 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107e9a9; continue; }
  pc = 0x1107e97c; continue;
 }
 0x1107e97c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107e98f; continue; }
  pc = 0x1107e980; continue;
 }
 0x1107e980 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107e98c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107e98f; continue;
 }
 0x1107e98f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107e997); f_1109df30(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1107e9a3; continue; }
  pc = 0x1107e99b; continue;
 }
 0x1107e99b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x1107e9a3); f_1107e780(cpu);
  pc = 0x1107e9a3; continue;
 }
 0x1107e9a3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107e9a9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107e9b5); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e9c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e9c0); }
 let mut pc: u32 = 0x1107e9c0;
 loop { match pc {
 0x1107e9c0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x112c8468u32; cpu.ecx = v; }
  cpu.push(0x1107e9cb); f_1110b800(cpu);
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e9d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e9d0); }
 let mut pc: u32 = 0x1107e9d0;
 loop { match pc {
 0x1107e9d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x2cu32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 2u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107e9f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107e9f0); }
 let mut pc: u32 = 0x1107e9f0;
 loop { match pc {
 0x1107e9f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = 0x111a824cu32; cpu.push(v); }
  let t = cpu.r32(0x50u32.wrapping_add(cpu.eax)); cpu.push(0x1107e9fa); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ea00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ea00); }
 let mut pc: u32 = 0x1107ea00;
 loop { match pc {
 0x1107ea00 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x4u32); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ea10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ea10); }
 let mut pc: u32 = 0x1107ea10;
 loop { match pc {
 0x1107ea10 => {
  { let v: u32 = cpu.or32(cpu.r32(0x160u32.wrapping_add(cpu.ecx)), 0x40000u32); cpu.w32(0x160u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ea20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ea20); }
 let mut pc: u32 = 0x1107ea20;
 loop { match pc {
 0x1107ea20 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1107ea53; continue; }
  pc = 0x1107ea34; continue;
 }
 0x1107ea34 => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153328u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1107ea53; continue; }
  pc = 0x1107ea44; continue;
 }
 0x1107ea44 => {
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153330u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1107ea5b; continue;
 }
 0x1107ea53 => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107ea5b; continue;
 }
 0x1107ea5b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107ea6e); f_11012640(cpu);
  { let v = 0x111953f8u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107ea7a); f_1100bde0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ea80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ea80); }
 let mut pc: u32 = 0x1107ea80;
 loop { match pc {
 0x1107ea80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.rf32(0x88u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153204u32); cpu.set_st(0, v); }
  { let v: u32 = 0x80u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x88u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.push(0x1107eab8); cpu.call(t);
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x111953f8u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107eacd); f_11012640(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107eae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107eae0); }
 let mut pc: u32 = 0x1107eae0;
 loop { match pc {
 0x1107eae0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107eb43; continue; }
  pc = 0x1107eaf0; continue;
 }
 0x1107eaf0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1107eb43; continue; }
  pc = 0x1107eaf7; continue;
 }
 0x1107eaf7 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1107eb1b; continue; }
  pc = 0x1107eafc; continue;
 }
 0x1107eafc => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x1107eb11; continue; }
  pc = 0x1107eb01; continue;
 }
 0x1107eb01 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107eb0e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107eb11; continue;
 }
 0x1107eb11 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107eb19); f_1109daa0(cpu);
  pc = 0x1107eb2d; continue;
 }
 0x1107eb1b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107eb28); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107eb2d; continue;
 }
 0x1107eb2d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x190u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107eb43 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x190u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107eb60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107eb60); }
 let mut pc: u32 = 0x1107eb60;
 loop { match pc {
 0x1107eb60 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xf4u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x8u32; cpu.ebx = v; }
  pc = 0x1107eb6e; continue;
 }
 0x1107eb6e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3ffu32); }
  if cpu.zf { pc = 0x1107ebbf; continue; }
  pc = 0x1107eb78; continue;
 }
 0x1107eb78 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1107eb84; continue; }
  pc = 0x1107eb7c; continue;
 }
 0x1107eb7c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1107eb95; continue; }
  pc = 0x1107eb84; continue;
 }
 0x1107eb84 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107eb92); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107eb95; continue;
 }
 0x1107eb95 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1107ebbf; continue; }
  pc = 0x1107ebb1; continue;
 }
 0x1107ebb1 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111a8750u32; cpu.push(v); }
  cpu.push(0x1107ebbf); f_11012640(cpu);
  pc = 0x1107ebbf; continue;
 }
 0x1107ebbf => {
  { let v: u32 = cpu.add32(cpu.edi, 0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1107eb6e; continue; }
  pc = 0x1107ebc5; continue;
 }
 0x1107ebc5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ebd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ebd0); }
 let mut pc: u32 = 0x1107ebd0;
 loop { match pc {
 0x1107ebd0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0x40u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ebe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ebe0); }
 let mut pc: u32 = 0x1107ebe0;
 loop { match pc {
 0x1107ebe0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = cpu.r32(0x10u32.wrapping_add(cpu.eax)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ebf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ebf0); }
 let mut pc: u32 = 0x1107ebf0;
 loop { match pc {
 0x1107ebf0 => {
  cpu.push(0x1107ebf5); f_1107ec00(cpu);
  pc = 0x1107ec30; continue;
 }
 0x1107ec30 => {
  { let v = 0x1107ec40u32; cpu.push(v); }
  cpu.push(0x1107ec3a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ec00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ec00); }
 let mut pc: u32 = 0x1107ec00;
 loop { match pc {
 0x1107ec00 => {
  { let v = 0x111772d8u32; cpu.push(v); }
  { let v = 0x1116cdf4u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11173638u32; cpu.push(v); }
  { let v: u32 = 0x11195738u32; cpu.ecx = v; }
  cpu.push(0x1107ec20); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ec40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ec40); }
 let mut pc: u32 = 0x1107ec40;
 loop { match pc {
 0x1107ec40 => {
  { let v: u32 = 0x11195738u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ec50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ec50); }
 let mut pc: u32 = 0x1107ec50;
 loop { match pc {
 0x1107ec50 => {
  cpu.push(0x1107ec55); f_1107ec60(cpu);
  pc = 0x1107ec90; continue;
 }
 0x1107ec90 => {
  { let v = 0x1107eca0u32; cpu.push(v); }
  cpu.push(0x1107ec9a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ec60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ec60); }
 let mut pc: u32 = 0x1107ec60;
 loop { match pc {
 0x1107ec60 => {
  { let v = 0x111772fcu32; cpu.push(v); }
  { let v = 0x11173db0u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11173db0u32; cpu.push(v); }
  { let v: u32 = 0x111955e0u32; cpu.ecx = v; }
  cpu.push(0x1107ec80); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107eca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107eca0); }
 let mut pc: u32 = 0x1107eca0;
 loop { match pc {
 0x1107eca0 => {
  { let v: u32 = 0x111955e0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ecb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ecb0); }
 let mut pc: u32 = 0x1107ecb0;
 loop { match pc {
 0x1107ecb0 => {
  cpu.push(0x1107ecb5); f_1107ecc0(cpu);
  pc = 0x1107ecf0; continue;
 }
 0x1107ecf0 => {
  { let v = 0x1107ed00u32; cpu.push(v); }
  cpu.push(0x1107ecfa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ecc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ecc0); }
 let mut pc: u32 = 0x1107ecc0;
 loop { match pc {
 0x1107ecc0 => {
  { let v = 0x1117732cu32; cpu.push(v); }
  { let v = 0x11177320u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111735f0u32; cpu.push(v); }
  { let v: u32 = 0x11195588u32; cpu.ecx = v; }
  cpu.push(0x1107ece0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ed00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ed00); }
 let mut pc: u32 = 0x1107ed00;
 loop { match pc {
 0x1107ed00 => {
  { let v: u32 = 0x11195588u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ed10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ed10); }
 let mut pc: u32 = 0x1107ed10;
 loop { match pc {
 0x1107ed10 => {
  cpu.push(0x1107ed15); f_1107ed20(cpu);
  pc = 0x1107ed50; continue;
 }
 0x1107ed50 => {
  { let v = 0x1107ed60u32; cpu.push(v); }
  cpu.push(0x1107ed5a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ed20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ed20); }
 let mut pc: u32 = 0x1107ed20;
 loop { match pc {
 0x1107ed20 => {
  { let v = 0x11177360u32; cpu.push(v); }
  { let v = 0x11177354u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116eb10u32; cpu.push(v); }
  { let v: u32 = 0x11195538u32; cpu.ecx = v; }
  cpu.push(0x1107ed40); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ed60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ed60); }
 let mut pc: u32 = 0x1107ed60;
 loop { match pc {
 0x1107ed60 => {
  { let v: u32 = 0x11195538u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107ed70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107ed70); }
 let mut pc: u32 = 0x1107ed70;
 loop { match pc {
 0x1107ed70 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a771u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { pc = 0x1107efaf; continue; }
  pc = 0x1107ed96; continue;
 }
 0x1107ed96 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if !cpu.zf { pc = 0x1107eda4; continue; }
  pc = 0x1107ed9e; continue;
 }
 0x1107ed9e => {
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.edi = v; }
  pc = 0x1107eda4; continue;
 }
 0x1107eda4 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if !cpu.zf { pc = 0x1107edb1; continue; }
  pc = 0x1107edac; continue;
 }
 0x1107edac => {
  { let v: u32 = 0x1117738cu32; cpu.ebx = v; }
  pc = 0x1107edb1; continue;
 }
 0x1107edb1 => {
  { let v = 0x26cu32; cpu.push(v); }
  cpu.push(0x1107edbb); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107edd3; continue; }
  pc = 0x1107edca; continue;
 }
 0x1107edca => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107edd1); f_111341c0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1107edd3; continue;
 }
 0x1107edd3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x1107ede3); cpu.call(t);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107edec); f_110768b0(cpu);
  { let v = 0x11193c50u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107edf8); f_110a2980(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1107ee0b); f_11075e70(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1d0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x260u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x9u32; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x6180001u32; cpu.w32(0x2b8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x1107ee6e); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x1107ee8e); cpu.call(t);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6cu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x1ecu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1107eeec; continue; }
  pc = 0x1107eec3; continue;
 }
 0x1107eec3 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x1fcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1f8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x1f4u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x90u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107eee9); f_1108b090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x1107eeec; continue;
 }
 0x1107eeec => {
  { let v = 0x44bb8000u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107eef8); f_1107beb0(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1107eeff); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107ef20; continue; }
  pc = 0x1107ef12; continue;
 }
 0x1107ef12 => {
  { let v = 0x11190058u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107ef1e); f_110a01f0(cpu);
  pc = 0x1107ef22; continue;
 }
 0x1107ef20 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107ef22; continue;
 }
 0x1107ef22 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116b5c4u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107ef39); f_1102bc40(cpu);
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107ef56); f_11136440(cpu);
  { let v = cpu.rf32(0x1e4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1107efaf; continue; }
  pc = 0x1107ef6c; continue;
 }
 0x1107ef6c => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1107ef73); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x2u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107ef94; continue; }
  pc = 0x1107ef86; continue;
 }
 0x1107ef86 => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107ef92); f_110a01f0(cpu);
  pc = 0x1107ef96; continue;
 }
 0x1107ef94 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107ef96; continue;
 }
 0x1107ef96 => {
  { let v: u32 = cpu.r32(0x1e4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107efaf); f_110a26b0(cpu);
  pc = 0x1107efaf; continue;
 }
 0x1107efaf => {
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
pub fn f_1107efd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107efd0); }
 let mut pc: u32 = 0x1107efd0;
 loop { match pc {
 0x1107efd0 => {
  cpu.push(0x1107efd5); f_1107efe0(cpu);
  pc = 0x1107f010; continue;
 }
 0x1107f010 => {
  { let v = 0x1107f020u32; cpu.push(v); }
  cpu.push(0x1107f01a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107efe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107efe0); }
 let mut pc: u32 = 0x1107efe0;
 loop { match pc {
 0x1107efe0 => {
  { let v = 0x230u32; cpu.push(v); }
  { let v = 0x1107f040u32; cpu.push(v); }
  { let v = 0x11177250u32; cpu.push(v); }
  { let v = 0x11173e7cu32; cpu.push(v); }
  { let v = 0x111773acu32; cpu.push(v); }
  { let v = 0x111773a0u32; cpu.push(v); }
  { let v: u32 = 0x11195788u32; cpu.ecx = v; }
  cpu.push(0x1107f008); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f020); }
 let mut pc: u32 = 0x1107f020;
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
 0x1107f020 => {
  { let v: u8 = cpu.r8(0x11195630u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107f03e; continue; }
  pc = 0x1107f02c; continue;
 }
 0x1107f02c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x11195630u32, v); }
  { let v: u32 = 0x11195788u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x1107f03e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f040); }
 let mut pc: u32 = 0x1107f040;
 loop { match pc {
 0x1107f040 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a78bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x230u32; cpu.push(v); }
  cpu.push(0x1107f060); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107f089; continue; }
  pc = 0x1107f073; continue;
 }
 0x1107f073 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107f07a); f_1107f140(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1107f089 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f0a0); }
 let mut pc: u32 = 0x1107f0a0;
 loop { match pc {
 0x1107f0a0 => {
  { let v: u32 = 0x11195788u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f0b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f0b0); }
 let mut pc: u32 = 0x1107f0b0;
 loop { match pc {
 0x1107f0b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x1107f0e9; continue; }
  pc = 0x1107f0c5; continue;
 }
 0x1107f0c5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107f0e9; continue; }
  pc = 0x1107f0cc; continue;
 }
 0x1107f0cc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107f0df; continue; }
  pc = 0x1107f0d0; continue;
 }
 0x1107f0d0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107f0dc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107f0df; continue;
 }
 0x1107f0df => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107f0e7); f_1109df30(cpu);
  pc = 0x1107f0fa; continue;
 }
 0x1107f0e9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107f0f5); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107f0fa; continue;
 }
 0x1107f0fa => {
  { let v = (cpu.r32(0x22cu32.wrapping_add(cpu.edi)) as i32 as f64); cpu.fpush(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(0x80u32); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1107f12e); f_1107ed70(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f140); }
 let mut pc: u32 = 0x1107f140;
 loop { match pc {
 0x1107f140 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x1107f148); f_11118260(cpu);
  { let v: u32 = 0x11154668u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x78u32; cpu.w32(0x22cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1cu32; cpu.w32(0x200u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f170); }
 let mut pc: u32 = 0x1107f170;
 loop { match pc {
 0x1107f170 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107f1a9; continue; }
  pc = 0x1107f185; continue;
 }
 0x1107f185 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107f1a9; continue; }
  pc = 0x1107f18c; continue;
 }
 0x1107f18c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107f19f; continue; }
  pc = 0x1107f190; continue;
 }
 0x1107f190 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107f19c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107f19f; continue;
 }
 0x1107f19f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107f1a7); f_1109daa0(cpu);
  pc = 0x1107f1ba; continue;
 }
 0x1107f1a9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107f1b5); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107f1ba; continue;
 }
 0x1107f1ba => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x22cu32.wrapping_add(cpu.ebx), v); }
  if (cpu.sf == cpu.of) { pc = 0x1107f1ce; continue; }
  pc = 0x1107f1c4; continue;
 }
 0x1107f1c4 => {
  { let v: u32 = 0x0u32; cpu.w32(0x22cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x1107f1ce; continue;
 }
 0x1107f1ce => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f1e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f1e0); }
 let mut pc: u32 = 0x1107f1e0;
 loop { match pc {
 0x1107f1e0 => {
  cpu.push(0x1107f1e5); f_1107f1f0(cpu);
  pc = 0x1107f220; continue;
 }
 0x1107f220 => {
  { let v = 0x1107f230u32; cpu.push(v); }
  cpu.push(0x1107f22a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f1f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f1f0); }
 let mut pc: u32 = 0x1107f1f0;
 loop { match pc {
 0x1107f1f0 => {
  { let v = 0x240u32; cpu.push(v); }
  { let v = 0x1107f250u32; cpu.push(v); }
  { let v = 0x11177270u32; cpu.push(v); }
  { let v = 0x11173e7cu32; cpu.push(v); }
  { let v = 0x111773ccu32; cpu.push(v); }
  { let v = 0x111773bcu32; cpu.push(v); }
  { let v: u32 = 0x111956b8u32; cpu.ecx = v; }
  cpu.push(0x1107f218); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f230); }
 let mut pc: u32 = 0x1107f230;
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
 0x1107f230 => {
  { let v: u8 = cpu.r8(0x111955d8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107f24e; continue; }
  pc = 0x1107f23c; continue;
 }
 0x1107f23c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111955d8u32, v); }
  { let v: u32 = 0x111956b8u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x1107f24e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f250); }
 let mut pc: u32 = 0x1107f250;
 loop { match pc {
 0x1107f250 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a7abu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x240u32; cpu.push(v); }
  cpu.push(0x1107f270); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107f299; continue; }
  pc = 0x1107f283; continue;
 }
 0x1107f283 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107f28a); f_1107f650(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1107f299 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f2b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f2b0); }
 let mut pc: u32 = 0x1107f2b0;
 loop { match pc {
 0x1107f2b0 => {
  { let v: u32 = 0x111956b8u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f2c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f2c0); }
 let mut pc: u32 = 0x1107f2c0;
 loop { match pc {
 0x1107f2c0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a7e9u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x38u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  if cpu.zf { pc = 0x1107f3cc; continue; }
  pc = 0x1107f30a; continue;
 }
 0x1107f30a => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x1107f3cc; continue; }
  pc = 0x1107f313; continue;
 }
 0x1107f313 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107f31a); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107f321); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1107f336; continue; }
  pc = 0x1107f32b; continue;
 }
 0x1107f32b => {
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x1107f336; continue;
 }
 0x1107f336 => {
  { let v = cpu.rf32(0x230u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0xbf800000u32; cpu.w32(0x1d4u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x1107f388; continue; }
  pc = 0x1107f353; continue;
 }
 0x1107f353 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) | 0x80u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x264u32.wrapping_add(cpu.eax)), cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1107f376; continue; }
  pc = 0x1107f370; continue;
 }
 0x1107f370 => {
  { let v: u32 = cpu.r32(0x1f8u32.wrapping_add(cpu.eax)) | cpu.edi; cpu.w32(0x1f8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1107f376; continue;
 }
 0x1107f376 => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x234u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x230u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  pc = 0x1107f388; continue;
 }
 0x1107f388 => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.esi)), 0x2u8); }
  if cpu.zf { pc = 0x1107f3e0; continue; }
  pc = 0x1107f38e; continue;
 }
 0x1107f38e => {
  { let v: u32 = cpu.r32(0x23cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107f39d); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532fcu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) - cpu.rf32(0x11153204u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153204u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x22cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1107f3ea; continue;
 }
 0x1107f3cc => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1107f3d8); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1107f32b; continue;
 }
 0x1107f3e0 => {
  { let v: u32 = cpu.r32(0x22cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107f3ea; continue;
 }
 0x1107f3ea => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1107f3f1); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107f414; continue; }
  pc = 0x1107f404; continue;
 }
 0x1107f404 => {
  { let v = 0x112caab0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107f410); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1107f416; continue;
 }
 0x1107f414 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1107f416; continue;
 }
 0x1107f416 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1107f466; continue; }
  pc = 0x1107f424; continue;
 }
 0x1107f424 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x1107f42b); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = 0x1u32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107f452; continue; }
  pc = 0x1107f440; continue;
 }
 0x1107f440 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1107f44e); f_11028fc0(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  pc = 0x1107f454; continue;
 }
 0x1107f452 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x1107f454; continue;
 }
 0x1107f454 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1107f462); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x1107f466; continue;
 }
 0x1107f466 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x1107f470); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107f485); f_110287d0(cpu);
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107f492); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x1107f4a1); f_110a26b0(cpu);
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x230u32.wrapping_add(cpu.esi)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1107f532; continue; }
  pc = 0x1107f4b4; continue;
 }
 0x1107f4b4 => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x1107f4f3; continue; }
  pc = 0x1107f4ba; continue;
 }
 0x1107f4ba => {
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v = 0x112caab0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x230u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x1d4u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  cpu.push(0x1107f4e2); f_110a2980(cpu);
  { let v: u32 = cpu.r32(0x158u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x154u32.wrapping_add(cpu.esi), v); }
  pc = 0x1107f638; continue;
 }
 0x1107f4f3 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1107f4fa); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x3u32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107f51b; continue; }
  pc = 0x1107f50d; continue;
 }
 0x1107f50d => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107f519); f_110a01f0(cpu);
  pc = 0x1107f51d; continue;
 }
 0x1107f51b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107f51d; continue;
 }
 0x1107f51d => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107f52d); f_110a26b0(cpu);
  pc = 0x1107f638; continue;
 }
 0x1107f532 => {
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x44u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1107f541); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x58u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x44u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x54u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x48u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1107f56e); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x58u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x48u32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x58u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x4cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1107f59b); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = (cpu.r32(0x58u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  { let v = cpu.st(0) * cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x4cu32.wrapping_add(cpu.esi)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if cpu.zf { pc = 0x1107f5fb; continue; }
  pc = 0x1107f5c0; continue;
 }
 0x1107f5c0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.rf32(0x1a4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532ecu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x58u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1107f5d8); f_11139d6b(cpu);
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153c98u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153204u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x58u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x58u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1107f603; continue;
 }
 0x1107f5fb => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  pc = 0x1107f603; continue;
 }
 0x1107f603 => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = (cpu.r32(0x238u32.wrapping_add(cpu.esi)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x1107f635); f_1107ed70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  pc = 0x1107f638; continue;
 }
 0x1107f638 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x44u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f650); }
 let mut pc: u32 = 0x1107f650;
 loop { match pc {
 0x1107f650 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a81eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107f675); f_11118260(cpu);
  { let v: u32 = 0x111546e8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11197120u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1107f730; continue; }
  pc = 0x1107f68e; continue;
 }
 0x1107f68e => {
  { let v: u32 = 0x3e800000u32; cpu.eax = v; }
  { let v: u32 = 0x78u32; cpu.w32(0x238u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x22cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x23cu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x3f800000u32; cpu.w32(0x234u32.wrapping_add(cpu.esi), v); }
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  { let v: u32 = cpu.ebx; cpu.w32(0x230u32.wrapping_add(cpu.esi), v); }
  { let v = 0x50u32; cpu.push(v); }
  if cpu.zf { pc = 0x1107f6e5; continue; }
  pc = 0x1107f6c2; continue;
 }
 0x1107f6c2 => {
  cpu.push(0x1107f6c7); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107f708; continue; }
  pc = 0x1107f6d7; continue;
 }
 0x1107f6d7 => {
  { let v = 0x11193d48u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107f6e3); f_110a01f0(cpu);
  pc = 0x1107f70a; continue;
 }
 0x1107f6e5 => {
  cpu.push(0x1107f6ea); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107f708; continue; }
  pc = 0x1107f6fa; continue;
 }
 0x1107f6fa => {
  { let v = 0x111943d8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107f706); f_110a01f0(cpu);
  pc = 0x1107f70a; continue;
 }
 0x1107f708 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107f70a; continue;
 }
 0x1107f70a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xbf800000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1107f71c); f_110a26b0(cpu);
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1cu32; cpu.w32(0x200u32.wrapping_add(cpu.esi), v); }
  pc = 0x1107f730; continue;
 }
 0x1107f730 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f750); }
 let mut pc: u32 = 0x1107f750;
 loop { match pc {
 0x1107f750 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1107f789; continue; }
  pc = 0x1107f765; continue;
 }
 0x1107f765 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107f789; continue; }
  pc = 0x1107f76c; continue;
 }
 0x1107f76c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107f77f; continue; }
  pc = 0x1107f770; continue;
 }
 0x1107f770 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107f77c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1107f77f; continue;
 }
 0x1107f77f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107f787); f_1109daa0(cpu);
  pc = 0x1107f79a; continue;
 }
 0x1107f789 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1107f795); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1107f79a; continue;
 }
 0x1107f79a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x238u32.wrapping_add(cpu.ebx), v); }
  if (cpu.sf == cpu.of) { pc = 0x1107f7ae; continue; }
  pc = 0x1107f7a4; continue;
 }
 0x1107f7a4 => {
  { let v: u32 = 0x0u32; cpu.w32(0x238u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1107f7ae; continue;
 }
 0x1107f7ae => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f7c0); }
 let mut pc: u32 = 0x1107f7c0;
 loop { match pc {
 0x1107f7c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x1107f803; continue; }
  pc = 0x1107f7d5; continue;
 }
 0x1107f7d5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107f803; continue; }
  pc = 0x1107f7dc; continue;
 }
 0x1107f7dc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107f7ef; continue; }
  pc = 0x1107f7e0; continue;
 }
 0x1107f7e0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107f7ec); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107f7ef; continue;
 }
 0x1107f7ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107f7f7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x234u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107f803 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107f80f); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x234u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f830); }
 let mut pc: u32 = 0x1107f830;
 loop { match pc {
 0x1107f830 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x1107f873; continue; }
  pc = 0x1107f845; continue;
 }
 0x1107f845 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107f873; continue; }
  pc = 0x1107f84c; continue;
 }
 0x1107f84c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107f85f; continue; }
  pc = 0x1107f850; continue;
 }
 0x1107f850 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107f85c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107f85f; continue;
 }
 0x1107f85f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107f867); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x22cu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107f873 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107f87f); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x22cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f8a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f8a0); }
 let mut pc: u32 = 0x1107f8a0;
 loop { match pc {
 0x1107f8a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x1107f8e3; continue; }
  pc = 0x1107f8b5; continue;
 }
 0x1107f8b5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1107f8e3; continue; }
  pc = 0x1107f8bc; continue;
 }
 0x1107f8bc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1107f8cf; continue; }
  pc = 0x1107f8c0; continue;
 }
 0x1107f8c0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x1107f8cc); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1107f8cf; continue;
 }
 0x1107f8cf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107f8d7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x23cu32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x1107f8e3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1107f8ef); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x23cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f910); }
 let mut pc: u32 = 0x1107f910;
 loop { match pc {
 0x1107f910 => {
  cpu.push(0x1107f915); f_1107f920(cpu);
  pc = 0x1107f950; continue;
 }
 0x1107f950 => {
  { let v = 0x1107f960u32; cpu.push(v); }
  cpu.push(0x1107f95a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f920); }
 let mut pc: u32 = 0x1107f920;
 loop { match pc {
 0x1107f920 => {
  { let v = 0x111773f8u32; cpu.push(v); }
  { let v = 0x111773ecu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111773e0u32; cpu.push(v); }
  { let v: u32 = 0x111956e8u32; cpu.ecx = v; }
  cpu.push(0x1107f940); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f960); }
 let mut pc: u32 = 0x1107f960;
 loop { match pc {
 0x1107f960 => {
  { let v: u32 = 0x111956e8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f970); }
 let mut pc: u32 = 0x1107f970;
 loop { match pc {
 0x1107f970 => {
  cpu.push(0x1107f975); f_1107f980(cpu);
  pc = 0x1107f9b0; continue;
 }
 0x1107f9b0 => {
  { let v = 0x1107f9c0u32; cpu.push(v); }
  cpu.push(0x1107f9ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f980); }
 let mut pc: u32 = 0x1107f980;
 loop { match pc {
 0x1107f980 => {
  { let v = 0x1117743cu32; cpu.push(v); }
  { let v = 0x11177430u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11177424u32; cpu.push(v); }
  { let v: u32 = 0x111957b8u32; cpu.ecx = v; }
  cpu.push(0x1107f9a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f9c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f9c0); }
 let mut pc: u32 = 0x1107f9c0;
 loop { match pc {
 0x1107f9c0 => {
  { let v: u32 = 0x111957b8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f9d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f9d0); }
 let mut pc: u32 = 0x1107f9d0;
 loop { match pc {
 0x1107f9d0 => {
  cpu.push(0x1107f9d5); f_1107f9e0(cpu);
  pc = 0x1107fa10; continue;
 }
 0x1107fa10 => {
  { let v = 0x1107fa20u32; cpu.push(v); }
  cpu.push(0x1107fa1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107f9e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107f9e0); }
 let mut pc: u32 = 0x1107f9e0;
 loop { match pc {
 0x1107f9e0 => {
  { let v = 0x11177484u32; cpu.push(v); }
  { let v = 0x11177474u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1117746cu32; cpu.push(v); }
  { let v: u32 = 0x11195668u32; cpu.ecx = v; }
  cpu.push(0x1107fa00); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107fa20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107fa20); }
 let mut pc: u32 = 0x1107fa20;
 loop { match pc {
 0x1107fa20 => {
  { let v: u32 = 0x11195668u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107fa30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107fa30); }
 let mut pc: u32 = 0x1107fa30;
 loop { match pc {
 0x1107fa30 => {
  cpu.push(0x1107fa35); f_1107fa40(cpu);
  pc = 0x1107fa70; continue;
 }
 0x1107fa70 => {
  { let v = 0x1107fa80u32; cpu.push(v); }
  cpu.push(0x1107fa7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107fa40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107fa40); }
 let mut pc: u32 = 0x1107fa40;
 loop { match pc {
 0x1107fa40 => {
  { let v = 0x254u32; cpu.push(v); }
  { let v = 0x1107faa0u32; cpu.push(v); }
  { let v = 0x111772a8u32; cpu.push(v); }
  { let v = 0x111773bcu32; cpu.push(v); }
  { let v = 0x111774b8u32; cpu.push(v); }
  { let v = 0x111774a8u32; cpu.push(v); }
  { let v: u32 = 0x11195638u32; cpu.ecx = v; }
  cpu.push(0x1107fa68); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107fa80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107fa80); }
 let mut pc: u32 = 0x1107fa80;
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
 0x1107fa80 => {
  { let v: u8 = cpu.r8(0x111955d9u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1107fa9e; continue; }
  pc = 0x1107fa8c; continue;
 }
 0x1107fa8c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x111955d9u32, v); }
  { let v: u32 = 0x11195638u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x1107fa9e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1107faa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1107faa0); }
 let mut pc: u32 = 0x1107faa0;
 loop { match pc {
 0x1107faa0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114a83bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x254u32; cpu.push(v); }
  cpu.push(0x1107fac0); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1107fae9; continue; }
  pc = 0x1107fad3; continue;
 }
 0x1107fad3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1107fada); f_11080450(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1107fae9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
