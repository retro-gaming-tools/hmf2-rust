#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_110f75b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f75b0); }
 let mut pc: u32 = 0x110f75b0;
 loop { match pc {
 0x110f75b0 => {
  cpu.push(0x110f75b5); f_110f75c0(cpu);
  pc = 0x110f75f0; continue;
 }
 0x110f75f0 => {
  { let v = 0x110f7600u32; cpu.push(v); }
  cpu.push(0x110f75fa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f75c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f75c0); }
 let mut pc: u32 = 0x110f75c0;
 loop { match pc {
 0x110f75c0 => {
  { let v = 0x11183d08u32; cpu.push(v); }
  { let v = 0x11183ce4u32; cpu.push(v); }
  { let v = 0x1116b49cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183cd4u32; cpu.push(v); }
  { let v: u32 = 0x112c6790u32; cpu.ecx = v; }
  cpu.push(0x110f75e0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7600); }
 let mut pc: u32 = 0x110f7600;
 loop { match pc {
 0x110f7600 => {
  { let v: u32 = 0x112c6790u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7610); }
 let mut pc: u32 = 0x110f7610;
 loop { match pc {
 0x110f7610 => {
  cpu.push(0x110f7615); f_110f7620(cpu);
  pc = 0x110f7650; continue;
 }
 0x110f7650 => {
  { let v = 0x110f7660u32; cpu.push(v); }
  cpu.push(0x110f765a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7620(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7620); }
 let mut pc: u32 = 0x110f7620;
 loop { match pc {
 0x110f7620 => {
  { let v = 0x11183d7cu32; cpu.push(v); }
  { let v = 0x11183ce4u32; cpu.push(v); }
  { let v = 0x1116b49cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183d68u32; cpu.push(v); }
  { let v: u32 = 0x112c68d0u32; cpu.ecx = v; }
  cpu.push(0x110f7640); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7660); }
 let mut pc: u32 = 0x110f7660;
 loop { match pc {
 0x110f7660 => {
  { let v: u32 = 0x112c68d0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7670); }
 let mut pc: u32 = 0x110f7670;
 loop { match pc {
 0x110f7670 => {
  cpu.push(0x110f7675); f_110f7680(cpu);
  pc = 0x110f76b0; continue;
 }
 0x110f76b0 => {
  { let v = 0x110f76c0u32; cpu.push(v); }
  cpu.push(0x110f76ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7680); }
 let mut pc: u32 = 0x110f7680;
 loop { match pc {
 0x110f7680 => {
  { let v = 0x11183df4u32; cpu.push(v); }
  { let v = 0x11183de8u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183de0u32; cpu.push(v); }
  { let v: u32 = 0x112c70d0u32; cpu.ecx = v; }
  cpu.push(0x110f76a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f76c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f76c0); }
 let mut pc: u32 = 0x110f76c0;
 loop { match pc {
 0x110f76c0 => {
  { let v: u32 = 0x112c70d0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f76d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f76d0); }
 let mut pc: u32 = 0x110f76d0;
 loop { match pc {
 0x110f76d0 => {
  cpu.push(0x110f76d5); f_110f76e0(cpu);
  pc = 0x110f7710; continue;
 }
 0x110f7710 => {
  { let v = 0x110f7720u32; cpu.push(v); }
  cpu.push(0x110f771a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f76e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f76e0); }
 let mut pc: u32 = 0x110f76e0;
 loop { match pc {
 0x110f76e0 => {
  { let v = 0x11183e2cu32; cpu.push(v); }
  { let v = 0x11183e20u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1116f380u32; cpu.push(v); }
  { let v: u32 = 0x112c69a0u32; cpu.ecx = v; }
  cpu.push(0x110f7700); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7720); }
 let mut pc: u32 = 0x110f7720;
 loop { match pc {
 0x110f7720 => {
  { let v: u32 = 0x112c69a0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7730(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7730); }
 let mut pc: u32 = 0x110f7730;
 loop { match pc {
 0x110f7730 => {
  cpu.push(0x110f7735); f_110f7740(cpu);
  pc = 0x110f7770; continue;
 }
 0x110f7770 => {
  { let v = 0x110f7780u32; cpu.push(v); }
  cpu.push(0x110f777a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7740); }
 let mut pc: u32 = 0x110f7740;
 loop { match pc {
 0x110f7740 => {
  { let v = 0x11183ef4u32; cpu.push(v); }
  { let v = 0x11183ec4u32; cpu.push(v); }
  { let v = 0x1116bb14u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183eb4u32; cpu.push(v); }
  { let v: u32 = 0x112c6db0u32; cpu.ecx = v; }
  cpu.push(0x110f7760); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7780); }
 let mut pc: u32 = 0x110f7780;
 loop { match pc {
 0x110f7780 => {
  { let v: u32 = 0x112c6db0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7790); }
 let mut pc: u32 = 0x110f7790;
 loop { match pc {
 0x110f7790 => {
  cpu.push(0x110f7795); f_110f77a0(cpu);
  pc = 0x110f77d0; continue;
 }
 0x110f77d0 => {
  { let v = 0x110f77e0u32; cpu.push(v); }
  cpu.push(0x110f77da); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f77a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f77a0); }
 let mut pc: u32 = 0x110f77a0;
 loop { match pc {
 0x110f77a0 => {
  { let v = 0x11183f5cu32; cpu.push(v); }
  { let v = 0x11183ec4u32; cpu.push(v); }
  { let v = 0x1116bb14u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183f48u32; cpu.push(v); }
  { let v: u32 = 0x112c74c0u32; cpu.ecx = v; }
  cpu.push(0x110f77c0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f77e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f77e0); }
 let mut pc: u32 = 0x110f77e0;
 loop { match pc {
 0x110f77e0 => {
  { let v: u32 = 0x112c74c0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f77f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f77f0); }
 let mut pc: u32 = 0x110f77f0;
 loop { match pc {
 0x110f77f0 => {
  cpu.push(0x110f77f5); f_110f7800(cpu);
  pc = 0x110f7830; continue;
 }
 0x110f7830 => {
  { let v = 0x110f7840u32; cpu.push(v); }
  cpu.push(0x110f783a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7800); }
 let mut pc: u32 = 0x110f7800;
 loop { match pc {
 0x110f7800 => {
  { let v = 0x11183fc0u32; cpu.push(v); }
  { let v = 0x11183e20u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183fb4u32; cpu.push(v); }
  { let v: u32 = 0x112c71c0u32; cpu.ecx = v; }
  cpu.push(0x110f7820); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7840); }
 let mut pc: u32 = 0x110f7840;
 loop { match pc {
 0x110f7840 => {
  { let v: u32 = 0x112c71c0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7850); }
 let mut pc: u32 = 0x110f7850;
 loop { match pc {
 0x110f7850 => {
  cpu.push(0x110f7855); f_110f7860(cpu);
  pc = 0x110f7890; continue;
 }
 0x110f7890 => {
  { let v = 0x110f78a0u32; cpu.push(v); }
  cpu.push(0x110f789a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7860); }
 let mut pc: u32 = 0x110f7860;
 loop { match pc {
 0x110f7860 => {
  { let v = 0x11183ffcu32; cpu.push(v); }
  { let v = 0x11183e20u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11183fecu32; cpu.push(v); }
  { let v: u32 = 0x112c6c20u32; cpu.ecx = v; }
  cpu.push(0x110f7880); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f78a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f78a0); }
 let mut pc: u32 = 0x110f78a0;
 loop { match pc {
 0x110f78a0 => {
  { let v: u32 = 0x112c6c20u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f78b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f78b0); }
 let mut pc: u32 = 0x110f78b0;
 loop { match pc {
 0x110f78b0 => {
  cpu.push(0x110f78b5); f_110f78c0(cpu);
  pc = 0x110f78f0; continue;
 }
 0x110f78f0 => {
  { let v = 0x110f7900u32; cpu.push(v); }
  cpu.push(0x110f78fa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f78c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f78c0); }
 let mut pc: u32 = 0x110f78c0;
 loop { match pc {
 0x110f78c0 => {
  { let v = 0x11184040u32; cpu.push(v); }
  { let v = 0x11175350u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184030u32; cpu.push(v); }
  { let v: u32 = 0x112c6ae0u32; cpu.ecx = v; }
  cpu.push(0x110f78e0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7900); }
 let mut pc: u32 = 0x110f7900;
 loop { match pc {
 0x110f7900 => {
  { let v: u32 = 0x112c6ae0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7910); }
 let mut pc: u32 = 0x110f7910;
 loop { match pc {
 0x110f7910 => {
  cpu.push(0x110f7915); f_110f7920(cpu);
  pc = 0x110f7950; continue;
 }
 0x110f7950 => {
  { let v = 0x110f7960u32; cpu.push(v); }
  cpu.push(0x110f795a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7920); }
 let mut pc: u32 = 0x110f7920;
 loop { match pc {
 0x110f7920 => {
  { let v = 0x11184090u32; cpu.push(v); }
  { let v = 0x11184080u32; cpu.push(v); }
  { let v = 0x1116c710u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184074u32; cpu.push(v); }
  { let v: u32 = 0x112c6740u32; cpu.ecx = v; }
  cpu.push(0x110f7940); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7960); }
 let mut pc: u32 = 0x110f7960;
 loop { match pc {
 0x110f7960 => {
  { let v: u32 = 0x112c6740u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7970); }
 let mut pc: u32 = 0x110f7970;
 loop { match pc {
 0x110f7970 => {
  cpu.push(0x110f7975); f_110f7980(cpu);
  pc = 0x110f79b0; continue;
 }
 0x110f79b0 => {
  { let v = 0x110f79c0u32; cpu.push(v); }
  cpu.push(0x110f79ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7980); }
 let mut pc: u32 = 0x110f7980;
 loop { match pc {
 0x110f7980 => {
  { let v = 0x111840e0u32; cpu.push(v); }
  { let v = 0x11184080u32; cpu.push(v); }
  { let v = 0x1116c710u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111840d0u32; cpu.push(v); }
  { let v: u32 = 0x112c66e8u32; cpu.ecx = v; }
  cpu.push(0x110f79a0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f79c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f79c0); }
 let mut pc: u32 = 0x110f79c0;
 loop { match pc {
 0x110f79c0 => {
  { let v: u32 = 0x112c66e8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f79d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f79d0); }
 let mut pc: u32 = 0x110f79d0;
 loop { match pc {
 0x110f79d0 => {
  cpu.push(0x110f79d5); f_110f79e0(cpu);
  pc = 0x110f7a00; continue;
 }
 0x110f7a00 => {
  { let v = 0x110f7a10u32; cpu.push(v); }
  cpu.push(0x110f7a0a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f79e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f79e0); }
 let mut pc: u32 = 0x110f79e0;
 loop { match pc {
 0x110f79e0 => {
  { let v = 0x11184138u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184124u32; cpu.push(v); }
  { let v: u32 = 0x112c7030u32; cpu.ecx = v; }
  cpu.push(0x110f79fa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7a10); }
 let mut pc: u32 = 0x110f7a10;
 loop { match pc {
 0x110f7a10 => {
  { let v: u32 = 0x112c7030u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7a20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7a20); }
 let mut pc: u32 = 0x110f7a20;
 loop { match pc {
 0x110f7a20 => {
  cpu.push(0x110f7a25); f_110f7a30(cpu);
  pc = 0x110f7a60; continue;
 }
 0x110f7a60 => {
  { let v = 0x110f7a70u32; cpu.push(v); }
  cpu.push(0x110f7a6a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7a30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7a30); }
 let mut pc: u32 = 0x110f7a30;
 loop { match pc {
 0x110f7a30 => {
  { let v = 0x1118416cu32; cpu.push(v); }
  { let v = 0x11183e20u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118415cu32; cpu.push(v); }
  { let v: u32 = 0x112c6f90u32; cpu.ecx = v; }
  cpu.push(0x110f7a50); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7a70); }
 let mut pc: u32 = 0x110f7a70;
 loop { match pc {
 0x110f7a70 => {
  { let v: u32 = 0x112c6f90u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7a80); }
 let mut pc: u32 = 0x110f7a80;
 loop { match pc {
 0x110f7a80 => {
  cpu.push(0x110f7a85); f_110f7a90(cpu);
  pc = 0x110f7ac0; continue;
 }
 0x110f7ac0 => {
  { let v = 0x110f7ad0u32; cpu.push(v); }
  cpu.push(0x110f7aca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7a90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7a90); }
 let mut pc: u32 = 0x110f7a90;
 loop { match pc {
 0x110f7a90 => {
  { let v = 0x111841bcu32; cpu.push(v); }
  { let v = 0x11183e20u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111841b0u32; cpu.push(v); }
  { let v: u32 = 0x112c6b80u32; cpu.ecx = v; }
  cpu.push(0x110f7ab0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7ad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7ad0); }
 let mut pc: u32 = 0x110f7ad0;
 loop { match pc {
 0x110f7ad0 => {
  { let v: u32 = 0x112c6b80u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7ae0); }
 let mut pc: u32 = 0x110f7ae0;
 loop { match pc {
 0x110f7ae0 => {
  cpu.push(0x110f7ae5); f_110f7af0(cpu);
  pc = 0x110f7b20; continue;
 }
 0x110f7b20 => {
  { let v = 0x110f7b30u32; cpu.push(v); }
  cpu.push(0x110f7b2a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7af0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7af0); }
 let mut pc: u32 = 0x110f7af0;
 loop { match pc {
 0x110f7af0 => {
  { let v = 0x1118420cu32; cpu.push(v); }
  { let v = 0x11183e20u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184200u32; cpu.push(v); }
  { let v: u32 = 0x112c6bd0u32; cpu.ecx = v; }
  cpu.push(0x110f7b10); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7b30); }
 let mut pc: u32 = 0x110f7b30;
 loop { match pc {
 0x110f7b30 => {
  { let v: u32 = 0x112c6bd0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7b40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7b40); }
 let mut pc: u32 = 0x110f7b40;
 loop { match pc {
 0x110f7b40 => {
  cpu.push(0x110f7b45); f_110f7b50(cpu);
  pc = 0x110f7b80; continue;
 }
 0x110f7b80 => {
  { let v = 0x110f7b90u32; cpu.push(v); }
  cpu.push(0x110f7b8a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7b50); }
 let mut pc: u32 = 0x110f7b50;
 loop { match pc {
 0x110f7b50 => {
  { let v = 0x1118425cu32; cpu.push(v); }
  { let v = 0x11183e20u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184250u32; cpu.push(v); }
  { let v: u32 = 0x112c6a90u32; cpu.ecx = v; }
  cpu.push(0x110f7b70); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7b90); }
 let mut pc: u32 = 0x110f7b90;
 loop { match pc {
 0x110f7b90 => {
  { let v: u32 = 0x112c6a90u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7ba0); }
 let mut pc: u32 = 0x110f7ba0;
 loop { match pc {
 0x110f7ba0 => {
  cpu.push(0x110f7ba5); f_110f7bb0(cpu);
  pc = 0x110f7be0; continue;
 }
 0x110f7be0 => {
  { let v = 0x110f7bf0u32; cpu.push(v); }
  cpu.push(0x110f7bea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7bb0); }
 let mut pc: u32 = 0x110f7bb0;
 loop { match pc {
 0x110f7bb0 => {
  { let v = 0x111842b4u32; cpu.push(v); }
  { let v = 0x111842acu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111842a0u32; cpu.push(v); }
  { let v: u32 = 0x112c67e0u32; cpu.ecx = v; }
  cpu.push(0x110f7bd0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7bf0); }
 let mut pc: u32 = 0x110f7bf0;
 loop { match pc {
 0x110f7bf0 => {
  { let v: u32 = 0x112c67e0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7c00); }
 let mut pc: u32 = 0x110f7c00;
 loop { match pc {
 0x110f7c00 => {
  cpu.push(0x110f7c05); f_110f7c10(cpu);
  pc = 0x110f7c40; continue;
 }
 0x110f7c40 => {
  { let v = 0x110f7c50u32; cpu.push(v); }
  cpu.push(0x110f7c4a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7c10); }
 let mut pc: u32 = 0x110f7c10;
 loop { match pc {
 0x110f7c10 => {
  { let v = 0x111842f4u32; cpu.push(v); }
  { let v = 0x111842ecu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111842e0u32; cpu.push(v); }
  { let v: u32 = 0x112c6830u32; cpu.ecx = v; }
  cpu.push(0x110f7c30); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7c50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7c50); }
 let mut pc: u32 = 0x110f7c50;
 loop { match pc {
 0x110f7c50 => {
  { let v: u32 = 0x112c6830u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7c60); }
 let mut pc: u32 = 0x110f7c60;
 loop { match pc {
 0x110f7c60 => {
  cpu.push(0x110f7c65); f_110f7c70(cpu);
  pc = 0x110f7ca0; continue;
 }
 0x110f7ca0 => {
  { let v = 0x110f7cb0u32; cpu.push(v); }
  cpu.push(0x110f7caa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7c70); }
 let mut pc: u32 = 0x110f7c70;
 loop { match pc {
 0x110f7c70 => {
  { let v = 0x11184334u32; cpu.push(v); }
  { let v = 0x1118432cu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184320u32; cpu.push(v); }
  { let v: u32 = 0x112c6880u32; cpu.ecx = v; }
  cpu.push(0x110f7c90); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7cb0); }
 let mut pc: u32 = 0x110f7cb0;
 loop { match pc {
 0x110f7cb0 => {
  { let v: u32 = 0x112c6880u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7cc0); }
 let mut pc: u32 = 0x110f7cc0;
 loop { match pc {
 0x110f7cc0 => {
  cpu.push(0x110f7cc5); f_110f7cd0(cpu);
  pc = 0x110f7d00; continue;
 }
 0x110f7d00 => {
  { let v = 0x110f7d10u32; cpu.push(v); }
  cpu.push(0x110f7d0a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7cd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7cd0); }
 let mut pc: u32 = 0x110f7cd0;
 loop { match pc {
 0x110f7cd0 => {
  { let v = 0x11184374u32; cpu.push(v); }
  { let v = 0x11175594u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184360u32; cpu.push(v); }
  { let v: u32 = 0x112c6e00u32; cpu.ecx = v; }
  cpu.push(0x110f7cf0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7d10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7d10); }
 let mut pc: u32 = 0x110f7d10;
 loop { match pc {
 0x110f7d10 => {
  { let v: u32 = 0x112c6e00u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7d20); }
 let mut pc: u32 = 0x110f7d20;
 loop { match pc {
 0x110f7d20 => {
  cpu.push(0x110f7d25); f_110f7d30(cpu);
  pc = 0x110f7d60; continue;
 }
 0x110f7d60 => {
  { let v = 0x110f7d70u32; cpu.push(v); }
  cpu.push(0x110f7d6a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7d30); }
 let mut pc: u32 = 0x110f7d30;
 loop { match pc {
 0x110f7d30 => {
  { let v = 0x111843d0u32; cpu.push(v); }
  { let v = 0x11175594u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111843c0u32; cpu.push(v); }
  { let v: u32 = 0x112c7210u32; cpu.ecx = v; }
  cpu.push(0x110f7d50); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7d70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7d70); }
 let mut pc: u32 = 0x110f7d70;
 loop { match pc {
 0x110f7d70 => {
  { let v: u32 = 0x112c7210u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7d80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7d80); }
 let mut pc: u32 = 0x110f7d80;
 loop { match pc {
 0x110f7d80 => {
  cpu.push(0x110f7d85); f_110f7d90(cpu);
  pc = 0x110f7dc0; continue;
 }
 0x110f7dc0 => {
  { let v = 0x110f7dd0u32; cpu.push(v); }
  cpu.push(0x110f7dca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7d90); }
 let mut pc: u32 = 0x110f7d90;
 loop { match pc {
 0x110f7d90 => {
  { let v = 0x11184424u32; cpu.push(v); }
  { let v = 0x11175594u32; cpu.push(v); }
  { let v = 0x1116bad4u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184418u32; cpu.push(v); }
  { let v: u32 = 0x112c6c70u32; cpu.ecx = v; }
  cpu.push(0x110f7db0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7dd0); }
 let mut pc: u32 = 0x110f7dd0;
 loop { match pc {
 0x110f7dd0 => {
  { let v: u32 = 0x112c6c70u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7de0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7de0); }
 let mut pc: u32 = 0x110f7de0;
 loop { match pc {
 0x110f7de0 => {
  cpu.push(0x110f7de5); f_110f7df0(cpu);
  pc = 0x110f7e20; continue;
 }
 0x110f7e20 => {
  { let v = 0x110f7e30u32; cpu.push(v); }
  cpu.push(0x110f7e2a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7df0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7df0); }
 let mut pc: u32 = 0x110f7df0;
 loop { match pc {
 0x110f7df0 => {
  { let v = 0x20u32; cpu.push(v); }
  { let v = 0x110f7e50u32; cpu.push(v); }
  { let v = 0x11183480u32; cpu.push(v); }
  { let v = 0x111702ecu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1118446cu32; cpu.push(v); }
  { let v: u32 = 0x112c6920u32; cpu.ecx = v; }
  cpu.push(0x110f7e12); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7e30); }
 let mut pc: u32 = 0x110f7e30;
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
 0x110f7e30 => {
  { let v: u8 = cpu.r8(0x112c6738u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f7e4e; continue; }
  pc = 0x110f7e3c; continue;
 }
 0x110f7e3c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112c6738u32, v); }
  { let v: u32 = 0x112c6920u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110f7e4e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7e50); }
 let mut pc: u32 = 0x110f7e50;
 loop { match pc {
 0x110f7e50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fa6bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x110f7e6d); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f7e96; continue; }
  pc = 0x110f7e80; continue;
 }
 0x110f7e80 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f7e87); f_110f7ec0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110f7e96 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7eb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7eb0); }
 let mut pc: u32 = 0x110f7eb0;
 loop { match pc {
 0x110f7eb0 => {
  { let v: u32 = 0x112c6920u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7ec0); }
 let mut pc: u32 = 0x110f7ec0;
 loop { match pc {
 0x110f7ec0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fa93u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f7ee4); f_11065c60(cpu);
  { let v: u32 = 0x11154038u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f7f00); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110f7f1b); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x11156a70u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7f50); }
 let mut pc: u32 = 0x110f7f50;
 loop { match pc {
 0x110f7f50 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110f7f58); f_110f7f70(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x110f7f68; continue; }
  pc = 0x110f7f5f; continue;
 }
 0x110f7f5f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f7f65); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110f7f68; continue;
 }
 0x110f7f68 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f7f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f7f70); }
 let mut pc: u32 = 0x110f7f70;
 loop { match pc {
 0x110f7f70 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fab3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f7fc9; continue; }
  pc = 0x110f7f9d; continue;
 }
 0x110f7f9d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x110f7fc2; continue; }
  pc = 0x110f7fa6; continue;
 }
 0x110f7fa6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f7fc2; continue; }
  pc = 0x110f7faa; continue;
 }
 0x110f7faa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f7fb9; continue; }
  pc = 0x110f7fb0; continue;
 }
 0x110f7fb0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f7fb6); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f7fb9; continue;
 }
 0x110f7fb9 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f7fbf); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f7fc2; continue;
 }
 0x110f7fc2 => {
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  pc = 0x110f7fc9; continue;
 }
 0x110f7fc9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f8001; continue; }
  pc = 0x110f7fd5; continue;
 }
 0x110f7fd5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x110f7ffa; continue; }
  pc = 0x110f7fde; continue;
 }
 0x110f7fde => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f7ffa; continue; }
  pc = 0x110f7fe2; continue;
 }
 0x110f7fe2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f7ff1; continue; }
  pc = 0x110f7fe8; continue;
 }
 0x110f7fe8 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f7fee); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f7ff1; continue;
 }
 0x110f7ff1 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f7ff7); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f7ffa; continue;
 }
 0x110f7ffa => {
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  pc = 0x110f8001; continue;
 }
 0x110f8001 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f8010); f_110a2b70(cpu);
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
pub fn f_110f8030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8030); }
 let mut pc: u32 = 0x110f8030;
 loop { match pc {
 0x110f8030 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11183480u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f80e7; continue; }
  pc = 0x110f8041; continue;
 }
 0x110f8041 => {
  { let v: u32 = 0x11183480u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x110f8048; continue;
 }
 0x110f8048 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  cpu.push(0x110f8054); f_1100fc50(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110f8060; continue; }
  pc = 0x110f805c; continue;
 }
 0x110f805c => {
  { let v: u8 = (cpu.ebx as u8) ^ (cpu.ebx as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x110f8096; continue;
 }
 0x110f8060 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x110f8064; continue;
 }
 0x110f8064 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x110f808c; continue; }
  pc = 0x110f806e; continue;
 }
 0x110f806e => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f8088; continue; }
  pc = 0x110f8072; continue;
 }
 0x110f8072 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x110f808c; continue; }
  pc = 0x110f807e; continue;
 }
 0x110f807e => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f8064; continue; }
  pc = 0x110f8088; continue;
 }
 0x110f8088 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f8091; continue;
 }
 0x110f808c => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110f8091; continue;
 }
 0x110f8091 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x110f8096; continue;
 }
 0x110f8096 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f80d3; continue; }
  pc = 0x110f809e; continue;
 }
 0x110f809e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110f80cb; continue; }
  pc = 0x110f80af; continue;
 }
 0x110f80af => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f80cb; continue; }
  pc = 0x110f80b3; continue;
 }
 0x110f80b3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f80c2; continue; }
  pc = 0x110f80b9; continue;
 }
 0x110f80b9 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f80bf); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f80c2; continue;
 }
 0x110f80c2 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f80c8); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f80cb; continue;
 }
 0x110f80cb => {
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x110f80d3; continue;
 }
 0x110f80d3 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x110f80f0; continue; }
  pc = 0x110f80d7; continue;
 }
 0x110f80d7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x8u32); cpu.ebp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  if !cpu.zf { pc = 0x110f8048; continue; }
  pc = 0x110f80e7; continue;
 }
 0x110f80e7 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f80f0 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8100); }
 let mut pc: u32 = 0x110f8100;
 loop { match pc {
 0x110f8100 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f812c; continue; }
  pc = 0x110f810f; continue;
 }
 0x110f810f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f8119); f_11116d20(cpu);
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
 0x110f812c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f8187; continue; }
  pc = 0x110f8132; continue;
 }
 0x110f8132 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110f81c7; continue; }
  pc = 0x110f813a; continue;
 }
 0x110f813a => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f8141); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110f8187; continue; }
  pc = 0x110f8149; continue;
 }
 0x110f8149 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f8187; continue; }
  pc = 0x110f8152; continue;
 }
 0x110f8152 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f816e; continue; }
  pc = 0x110f815e; continue;
 }
 0x110f815e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f815e; continue; }
  pc = 0x110f816e; continue;
 }
 0x110f816e => {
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
 0x110f8187 => {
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
  cpu.push(0x110f81a1); f_11116d20(cpu);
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
  pc = 0x110f81c7; continue;
 }
 0x110f81c7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f81d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f81d0); }
 let mut pc: u32 = 0x110f81d0;
 loop { match pc {
 0x110f81d0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f81e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f81e0); }
 let mut pc: u32 = 0x110f81e0;
 loop { match pc {
 0x110f81e0 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f81f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f81f0); }
 let mut pc: u32 = 0x110f81f0;
 loop { match pc {
 0x110f81f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110f821c; continue; }
  pc = 0x110f81ff; continue;
 }
 0x110f81ff => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f8209); f_11116d20(cpu);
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
 0x110f821c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f8277; continue; }
  pc = 0x110f8222; continue;
 }
 0x110f8222 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110f82b7; continue; }
  pc = 0x110f822a; continue;
 }
 0x110f822a => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f8231); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110f8277; continue; }
  pc = 0x110f8239; continue;
 }
 0x110f8239 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110f8277; continue; }
  pc = 0x110f8242; continue;
 }
 0x110f8242 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f825e; continue; }
  pc = 0x110f824e; continue;
 }
 0x110f824e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f824e; continue; }
  pc = 0x110f825e; continue;
 }
 0x110f825e => {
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
 0x110f8277 => {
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
  cpu.push(0x110f8291); f_11116d20(cpu);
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
  pc = 0x110f82b7; continue;
 }
 0x110f82b7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f82c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f82c0); }
 let mut pc: u32 = 0x110f82c0;
 loop { match pc {
 0x110f82c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f82cd); f_110f81f0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f82d8); f_1113a01e(cpu);
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f82f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f82f0); }
 let mut pc: u32 = 0x110f82f0;
 loop { match pc {
 0x110f82f0 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  f_11139dc4(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8300); }
 let mut pc: u32 = 0x110f8300;
 loop { match pc {
 0x110f8300 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x80u32); cpu.esp = v; }
  { let v = (cpu.r32(0x84u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v = 0x1116b780u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f8327); f_11139cae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f8336); f_110f81f0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8340); }
 let mut pc: u32 = 0x110f8340;
 loop { match pc {
 0x110f8340 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8350); }
 let mut pc: u32 = 0x110f8350;
 loop { match pc {
 0x110f8350 => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x80u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179cccu32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f837c); f_11139cae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f838b); f_110f81f0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f83a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f83a0); }
 let mut pc: u32 = 0x110f83a0;
 loop { match pc {
 0x110f83a0 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x80u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x94u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x98u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179cd0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f83fa); f_11139cae(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f8409); f_110f81f0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x80u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8420(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8420); }
 let mut pc: u32 = 0x110f8420;
 loop { match pc {
 0x110f8420 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x14u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8440); }
 let mut pc: u32 = 0x110f8440;
 loop { match pc {
 0x110f8440 => {
  cpu.push(0x110f8445); f_110f8450(cpu);
  pc = 0x110f8480; continue;
 }
 0x110f8480 => {
  { let v = 0x110f8490u32; cpu.push(v); }
  cpu.push(0x110f848a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8450); }
 let mut pc: u32 = 0x110f8450;
 loop { match pc {
 0x110f8450 => {
  { let v = 0x14u32; cpu.push(v); }
  { let v = 0x110f84b0u32; cpu.push(v); }
  { let v = 0x112c7510u32; cpu.push(v); }
  { let v = 0x1116ee5cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1118447cu32; cpu.push(v); }
  { let v: u32 = 0x112c7300u32; cpu.ecx = v; }
  cpu.push(0x110f8472); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8490); }
 let mut pc: u32 = 0x110f8490;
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
 0x110f8490 => {
  { let v: u8 = cpu.r8(0x112c6739u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f84ae; continue; }
  pc = 0x110f849c; continue;
 }
 0x110f849c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112c6739u32, v); }
  { let v: u32 = 0x112c7300u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110f84ae => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f84b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f84b0); }
 let mut pc: u32 = 0x110f84b0;
 loop { match pc {
 0x110f84b0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114facbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  cpu.push(0x110f84cd); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f84f6; continue; }
  pc = 0x110f84e0; continue;
 }
 0x110f84e0 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f84e7); f_110f8520(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110f84f6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8510); }
 let mut pc: u32 = 0x110f8510;
 loop { match pc {
 0x110f8510 => {
  { let v: u32 = 0x112c7300u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8520); }
 let mut pc: u32 = 0x110f8520;
 loop { match pc {
 0x110f8520 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fae8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110f853d); f_11065c60(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x11156a7cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8560); }
 let mut pc: u32 = 0x110f8560;
 loop { match pc {
 0x110f8560 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110f8568); f_110f8580(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x110f8578; continue; }
  pc = 0x110f856f; continue;
 }
 0x110f856f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f8575); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110f8578; continue;
 }
 0x110f8578 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8580); }
 let mut pc: u32 = 0x110f8580;
 loop { match pc {
 0x110f8580 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fb13u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11156a7cu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f85b1); f_110f85f0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f85c7; continue; }
  pc = 0x110f85be; continue;
 }
 0x110f85be => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f85c4); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f85c7; continue;
 }
 0x110f85c7 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f85df); f_11065c90(cpu);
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
pub fn f_110f85f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f85f0); }
 let mut pc: u32 = 0x110f85f0;
 loop { match pc {
 0x110f85f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  cpu.push(0x110f85f9); f_11029770(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8625; continue; }
  pc = 0x110f85ff; continue;
 }
 0x110f85ff => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x110f8600; continue;
 }
 0x110f8600 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f8608); f_110f8c20(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f8612); f_110f8a10(cpu);
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f861f; continue; }
  pc = 0x110f8616; continue;
 }
 0x110f8616 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110f861f); cpu.call(t);
  pc = 0x110f861f; continue;
 }
 0x110f861f => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f8600; continue; }
  pc = 0x110f8624; continue;
 }
 0x110f8624 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x110f8625; continue;
 }
 0x110f8625 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f8635; continue; }
  pc = 0x110f862c; continue;
 }
 0x110f862c => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f8632); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110f8635; continue;
 }
 0x110f8635 => {
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8650); }
 let mut pc: u32 = 0x110f8650;
 loop { match pc {
 0x110f8650 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f865f); f_110f81d0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f8667); f_110f8b00(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f868b; continue; }
  pc = 0x110f866b; continue;
 }
 0x110f866b => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f8672); f_110f81d0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1118449cu32; cpu.push(v); }
  { let v = 0x11184490u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f8683); f_11065cf0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f868b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f86a6; continue; }
  pc = 0x110f8692; continue;
 }
 0x110f8692 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f86a0); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f86a6; continue;
 }
 0x110f86a6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x110f8739; continue; }
  pc = 0x110f86b5; continue;
 }
 0x110f86b5 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f86e2; continue; }
  pc = 0x110f86bb; continue;
 }
 0x110f86bb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f86cb; continue; }
  pc = 0x110f86c2; continue;
 }
 0x110f86c2 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f86c8); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110f86cb; continue;
 }
 0x110f86cb => {
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8739; continue;
 }
 0x110f86e2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x110f86fd; continue; }
  pc = 0x110f86ec; continue;
 }
 0x110f86ec => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f86f5); f_11139d50(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8739; continue;
 }
 0x110f86fd => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f8704; continue; }
  pc = 0x110f8701; continue;
 }
 0x110f8701 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8704; continue;
 }
 0x110f8704 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f8710); f_11139d50(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8730; continue; }
  pc = 0x110f871f; continue;
 }
 0x110f871f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110f871f; continue; }
  pc = 0x110f8730; continue;
 }
 0x110f8730 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f8736); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110f8739; continue;
 }
 0x110f8739 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8750); }
 let mut pc: u32 = 0x110f8750;
 loop { match pc {
 0x110f8750 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fb2bu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f8775); f_110f8b00(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f879a; continue; }
  pc = 0x110f8779; continue;
 }
 0x110f8779 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1118449cu32; cpu.push(v); }
  { let v = 0x11184490u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f878a); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f8795); f_110f8b90(cpu);
  pc = 0x110f888c; continue;
 }
 0x110f879a => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x110f87a1); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f87bd; continue; }
  pc = 0x110f87b2; continue;
 }
 0x110f87b2 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f87b9); f_110f7ec0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f87bf; continue;
 }
 0x110f87bd => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f87bf; continue;
 }
 0x110f87bf => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f87cf); f_110f8100(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f87db); f_110f8300(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110f87f4; continue; }
  pc = 0x110f87e0; continue;
 }
 0x110f87e0 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f87ee); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f87f4; continue;
 }
 0x110f87f4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110f887a; continue; }
  pc = 0x110f87fe; continue;
 }
 0x110f87fe => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f881f; continue; }
  pc = 0x110f8804; continue;
 }
 0x110f8804 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110f8814; continue; }
  pc = 0x110f880b; continue;
 }
 0x110f880b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f8811); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f8814; continue;
 }
 0x110f8814 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f887a; continue;
 }
 0x110f881f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if !cpu.zf { pc = 0x110f883e; continue; }
  pc = 0x110f8829; continue;
 }
 0x110f8829 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f8836); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f887a; continue;
 }
 0x110f883e => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f8845; continue; }
  pc = 0x110f8842; continue;
 }
 0x110f8842 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8845; continue;
 }
 0x110f8845 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f8851); f_11139d50(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8871; continue; }
  pc = 0x110f8860; continue;
 }
 0x110f8860 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110f8860; continue; }
  pc = 0x110f8871; continue;
 }
 0x110f8871 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f8877); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f887a; continue;
 }
 0x110f887a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x110f888c; continue;
 }
 0x110f888c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f88b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f88b0); }
 let mut pc: u32 = 0x110f88b0;
 loop { match pc {
 0x110f88b0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fb4bu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f88d5); f_110f8b00(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f88fa; continue; }
  pc = 0x110f88d9; continue;
 }
 0x110f88d9 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1118449cu32; cpu.push(v); }
  { let v = 0x11184490u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f88ea); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f88f5); f_110f8b90(cpu);
  pc = 0x110f89ec; continue;
 }
 0x110f88fa => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x110f8901); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f891d; continue; }
  pc = 0x110f8912; continue;
 }
 0x110f8912 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f8919); f_110f7ec0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f891f; continue;
 }
 0x110f891d => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f891f; continue;
 }
 0x110f891f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f892f); f_110f8100(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f893b); f_110f82c0(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110f8954; continue; }
  pc = 0x110f8940; continue;
 }
 0x110f8940 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f894e); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8954; continue;
 }
 0x110f8954 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110f89da; continue; }
  pc = 0x110f895e; continue;
 }
 0x110f895e => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f897f; continue; }
  pc = 0x110f8964; continue;
 }
 0x110f8964 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110f8974; continue; }
  pc = 0x110f896b; continue;
 }
 0x110f896b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f8971); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f8974; continue;
 }
 0x110f8974 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f89da; continue;
 }
 0x110f897f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if !cpu.zf { pc = 0x110f899e; continue; }
  pc = 0x110f8989; continue;
 }
 0x110f8989 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f8996); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f89da; continue;
 }
 0x110f899e => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f89a5; continue; }
  pc = 0x110f89a2; continue;
 }
 0x110f89a2 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f89a5; continue;
 }
 0x110f89a5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f89b1); f_11139d50(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f89d1; continue; }
  pc = 0x110f89c0; continue;
 }
 0x110f89c0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110f89c0; continue; }
  pc = 0x110f89d1; continue;
 }
 0x110f89d1 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f89d7); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f89da; continue;
 }
 0x110f89da => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x110f89ec; continue;
 }
 0x110f89ec => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8a10); }
 let mut pc: u32 = 0x110f8a10;
 loop { match pc {
 0x110f8a10 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8a38; continue; }
  pc = 0x110f8a22; continue;
 }
 0x110f8a22 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  pc = 0x110f8a25; continue;
 }
 0x110f8a25 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ecx); }
  if cpu.zf { pc = 0x110f8a33; continue; }
  pc = 0x110f8a29; continue;
 }
 0x110f8a29 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x110f8a25; continue; }
  pc = 0x110f8a31; continue;
 }
 0x110f8a31 => {
  pc = 0x110f8a38; continue;
 }
 0x110f8a33 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f8a57; continue; }
  pc = 0x110f8a38; continue;
 }
 0x110f8a38 => {
  cpu.push(0x110f8a3d); f_110f81d0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111844d0u32; cpu.push(v); }
  { let v = 0x111844c0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f8a4e); f_11065cf0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f8a57 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8a8a; continue; }
  pc = 0x110f8a60; continue;
 }
 0x110f8a60 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x110f8a65; continue;
 }
 0x110f8a65 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ecx); }
  if cpu.zf { pc = 0x110f8a85; continue; }
  pc = 0x110f8a69; continue;
 }
 0x110f8a69 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x110f8a65; continue; }
  pc = 0x110f8a71; continue;
 }
 0x110f8a71 => {
  { let v = 0x1116dfbcu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110f8a7c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f8a85 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f8a9e; continue; }
  pc = 0x110f8a8a; continue;
 }
 0x110f8a8a => {
  { let v = 0x1116dfbcu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110f8a95); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f8a9e => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x110f8ab6; continue; }
  pc = 0x110f8aa2; continue;
 }
 0x110f8aa2 => {
  { let v = 0x1116e01cu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110f8aad); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f8ab6 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8ae1; continue; }
  pc = 0x110f8aba; continue;
 }
 0x110f8aba => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f8ae1; continue; }
  pc = 0x110f8abe; continue;
 }
 0x110f8abe => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if (cpu.sf == cpu.of) { pc = 0x110f8af1; continue; }
  pc = 0x110f8ac9; continue;
 }
 0x110f8ac9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110f8ac9; continue; }
  pc = 0x110f8adb; continue;
 }
 0x110f8adb => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f8ae1 => {
  { let v = 0x1116dfecu32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f8aee); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f8af1; continue;
 }
 0x110f8af1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8b00); }
 let mut pc: u32 = 0x110f8b00;
 loop { match pc {
 0x110f8b00 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110f8b78; continue; }
  pc = 0x110f8b17; continue;
 }
 0x110f8b17 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110f8b1b; continue;
 }
 0x110f8b1b => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8b24; continue; }
  pc = 0x110f8b1f; continue;
 }
 0x110f8b1f => {
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8b34; continue; }
  pc = 0x110f8b24; continue;
 }
 0x110f8b24 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f8b31); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f8b34; continue;
 }
 0x110f8b34 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ecx = v; }
  cpu.push(0x110f8b42); f_110f81d0(cpu);
  pc = 0x110f8b42; continue;
 }
 0x110f8b42 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x110f8b66; continue; }
  pc = 0x110f8b4a; continue;
 }
 0x110f8b4a => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f8b62; continue; }
  pc = 0x110f8b4e; continue;
 }
 0x110f8b4e => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x110f8b66; continue; }
  pc = 0x110f8b58; continue;
 }
 0x110f8b58 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f8b42; continue; }
  pc = 0x110f8b62; continue;
 }
 0x110f8b62 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f8b6b; continue;
 }
 0x110f8b66 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110f8b6b; continue;
 }
 0x110f8b6b => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f8b82; continue; }
  pc = 0x110f8b6f; continue;
 }
 0x110f8b6f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8b1b; continue; }
  pc = 0x110f8b78; continue;
 }
 0x110f8b78 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f8b82 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8b90); }
 let mut pc: u32 = 0x110f8b90;
 loop { match pc {
 0x110f8b90 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110f8c08; continue; }
  pc = 0x110f8ba7; continue;
 }
 0x110f8ba7 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8bb0; continue; }
  pc = 0x110f8bab; continue;
 }
 0x110f8bab => {
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8bc0; continue; }
  pc = 0x110f8bb0; continue;
 }
 0x110f8bb0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f8bbd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f8bc0; continue;
 }
 0x110f8bc0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110f8bd2); f_110f81d0(cpu);
  pc = 0x110f8bd2; continue;
 }
 0x110f8bd2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x110f8bf6; continue; }
  pc = 0x110f8bda; continue;
 }
 0x110f8bda => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110f8bf2; continue; }
  pc = 0x110f8bde; continue;
 }
 0x110f8bde => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x110f8bf6; continue; }
  pc = 0x110f8be8; continue;
 }
 0x110f8be8 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110f8bd2; continue; }
  pc = 0x110f8bf2; continue;
 }
 0x110f8bf2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f8bfb; continue;
 }
 0x110f8bf6 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110f8bfb; continue;
 }
 0x110f8bfb => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f8c12; continue; }
  pc = 0x110f8bff; continue;
 }
 0x110f8bff => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8ba7; continue; }
  pc = 0x110f8c08; continue;
 }
 0x110f8c08 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f8c12 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8c20); }
 let mut pc: u32 = 0x110f8c20;
 loop { match pc {
 0x110f8c20 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8c31; continue; }
  pc = 0x110f8c2c; continue;
 }
 0x110f8c2c => {
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8c4d; continue; }
  pc = 0x110f8c31; continue;
 }
 0x110f8c31 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f8c3e); cpu.call(t);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f8c4d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8c60); }
 let mut pc: u32 = 0x110f8c60;
 loop { match pc {
 0x110f8c60 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fb6bu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f8c85); f_110f8b90(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if !cpu.zf { pc = 0x110f8d77; continue; }
  pc = 0x110f8c91; continue;
 }
 0x110f8c91 => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x110f8c98); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f8cb2; continue; }
  pc = 0x110f8ca7; continue;
 }
 0x110f8ca7 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f8cae); f_110f7ec0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f8cb4; continue;
 }
 0x110f8cb2 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f8cb4; continue;
 }
 0x110f8cb4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f8cc8); f_110f8100(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110f8ce1; continue; }
  pc = 0x110f8ccd; continue;
 }
 0x110f8ccd => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f8cdb); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8ce1; continue;
 }
 0x110f8ce1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110f8d63; continue; }
  pc = 0x110f8ceb; continue;
 }
 0x110f8ceb => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f8d0c; continue; }
  pc = 0x110f8cf1; continue;
 }
 0x110f8cf1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110f8d01; continue; }
  pc = 0x110f8cf8; continue;
 }
 0x110f8cf8 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f8cfe); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f8d01; continue;
 }
 0x110f8d01 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8d63; continue;
 }
 0x110f8d0c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if !cpu.zf { pc = 0x110f8d27; continue; }
  pc = 0x110f8d16; continue;
 }
 0x110f8d16 => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f8d1f); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8d63; continue;
 }
 0x110f8d27 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f8d2e; continue; }
  pc = 0x110f8d2b; continue;
 }
 0x110f8d2b => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8d2e; continue;
 }
 0x110f8d2e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f8d3a); f_11139d50(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8d5a; continue; }
  pc = 0x110f8d49; continue;
 }
 0x110f8d49 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110f8d49; continue; }
  pc = 0x110f8d5a; continue;
 }
 0x110f8d5a => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f8d60); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f8d63; continue;
 }
 0x110f8d63 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8d77; continue;
 }
 0x110f8d77 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f8d83); f_110f8350(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8da0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8da0); }
 let mut pc: u32 = 0x110f8da0;
 loop { match pc {
 0x110f8da0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fb8bu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f8dc5); f_110f8b90(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if !cpu.zf { pc = 0x110f8eb7; continue; }
  pc = 0x110f8dd1; continue;
 }
 0x110f8dd1 => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x110f8dd8); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f8df2; continue; }
  pc = 0x110f8de7; continue;
 }
 0x110f8de7 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f8dee); f_110f7ec0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f8df4; continue;
 }
 0x110f8df2 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f8df4; continue;
 }
 0x110f8df4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f8e08); f_110f8100(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110f8e21; continue; }
  pc = 0x110f8e0d; continue;
 }
 0x110f8e0d => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f8e1b); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8e21; continue;
 }
 0x110f8e21 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110f8ea3; continue; }
  pc = 0x110f8e2b; continue;
 }
 0x110f8e2b => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f8e4c; continue; }
  pc = 0x110f8e31; continue;
 }
 0x110f8e31 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110f8e41; continue; }
  pc = 0x110f8e38; continue;
 }
 0x110f8e38 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f8e3e); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f8e41; continue;
 }
 0x110f8e41 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8ea3; continue;
 }
 0x110f8e4c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if !cpu.zf { pc = 0x110f8e67; continue; }
  pc = 0x110f8e56; continue;
 }
 0x110f8e56 => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f8e5f); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8ea3; continue;
 }
 0x110f8e67 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f8e6e; continue; }
  pc = 0x110f8e6b; continue;
 }
 0x110f8e6b => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8e6e; continue;
 }
 0x110f8e6e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f8e7a); f_11139d50(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8e9a; continue; }
  pc = 0x110f8e89; continue;
 }
 0x110f8e89 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110f8e89; continue; }
  pc = 0x110f8e9a; continue;
 }
 0x110f8e9a => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f8ea0); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f8ea3; continue;
 }
 0x110f8ea3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8eb7; continue;
 }
 0x110f8eb7 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f8ec3); f_110f8300(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f8ee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f8ee0); }
 let mut pc: u32 = 0x110f8ee0;
 loop { match pc {
 0x110f8ee0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fbabu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f8f05); f_110f8b90(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if !cpu.zf { pc = 0x110f8ff7; continue; }
  pc = 0x110f8f11; continue;
 }
 0x110f8f11 => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x110f8f18); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f8f32; continue; }
  pc = 0x110f8f27; continue;
 }
 0x110f8f27 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f8f2e); f_110f7ec0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f8f34; continue;
 }
 0x110f8f32 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f8f34; continue;
 }
 0x110f8f34 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f8f48); f_110f8100(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110f8f61; continue; }
  pc = 0x110f8f4d; continue;
 }
 0x110f8f4d => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f8f5b); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8f61; continue;
 }
 0x110f8f61 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110f8fe3; continue; }
  pc = 0x110f8f6b; continue;
 }
 0x110f8f6b => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f8f8c; continue; }
  pc = 0x110f8f71; continue;
 }
 0x110f8f71 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110f8f81; continue; }
  pc = 0x110f8f78; continue;
 }
 0x110f8f78 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f8f7e); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f8f81; continue;
 }
 0x110f8f81 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8fe3; continue;
 }
 0x110f8f8c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if !cpu.zf { pc = 0x110f8fa7; continue; }
  pc = 0x110f8f96; continue;
 }
 0x110f8f96 => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f8f9f); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8fe3; continue;
 }
 0x110f8fa7 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f8fae; continue; }
  pc = 0x110f8fab; continue;
 }
 0x110f8fab => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8fae; continue;
 }
 0x110f8fae => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f8fba); f_11139d50(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f8fda; continue; }
  pc = 0x110f8fc9; continue;
 }
 0x110f8fc9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110f8fc9; continue; }
  pc = 0x110f8fda; continue;
 }
 0x110f8fda => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f8fe0); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f8fe3; continue;
 }
 0x110f8fe3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f8ff7; continue;
 }
 0x110f8ff7 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9003); f_110f82c0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9020); }
 let mut pc: u32 = 0x110f9020;
 loop { match pc {
 0x110f9020 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fbcbu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9044); f_110f8b90(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x110f913e; continue; }
  pc = 0x110f904e; continue;
 }
 0x110f904e => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x110f9055); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f906f; continue; }
  pc = 0x110f9064; continue;
 }
 0x110f9064 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f906b); f_110f7ec0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f9071; continue;
 }
 0x110f906f => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f9071; continue;
 }
 0x110f9071 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f9081); f_110f8100(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f909c; continue; }
  pc = 0x110f9088; continue;
 }
 0x110f9088 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f9096); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f909c; continue;
 }
 0x110f909c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110f912e; continue; }
  pc = 0x110f90aa; continue;
 }
 0x110f90aa => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f90d7; continue; }
  pc = 0x110f90b0; continue;
 }
 0x110f90b0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f90c0; continue; }
  pc = 0x110f90b7; continue;
 }
 0x110f90b7 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f90bd); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f90c0; continue;
 }
 0x110f90c0 => {
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f912e; continue;
 }
 0x110f90d7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x110f90f2; continue; }
  pc = 0x110f90e1; continue;
 }
 0x110f90e1 => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f90ea); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f912e; continue;
 }
 0x110f90f2 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f90f9; continue; }
  pc = 0x110f90f6; continue;
 }
 0x110f90f6 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f90f9; continue;
 }
 0x110f90f9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f9105); f_11139d50(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f9125; continue; }
  pc = 0x110f9114; continue;
 }
 0x110f9114 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110f9114; continue; }
  pc = 0x110f9125; continue;
 }
 0x110f9125 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f912b); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f912e; continue;
 }
 0x110f912e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f913e; continue;
 }
 0x110f913e => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f914d; continue; }
  pc = 0x110f9146; continue;
 }
 0x110f9146 => {
  { let v = 0x111844bcu32; cpu.push(v); }
  pc = 0x110f915f; continue;
 }
 0x110f914d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11179cc8u32; cpu.push(v); }
  cpu.push(0x110f915b); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x110f915f; continue;
 }
 0x110f915f => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9166); f_110f82c0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9180); }
 let mut pc: u32 = 0x110f9180;
 loop { match pc {
 0x110f9180 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fbebu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f91a5); f_110f8b90(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if !cpu.zf { pc = 0x110f928f; continue; }
  pc = 0x110f91b1; continue;
 }
 0x110f91b1 => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x110f91b8); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f91d2; continue; }
  pc = 0x110f91c7; continue;
 }
 0x110f91c7 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f91ce); f_110f7ec0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110f91d4; continue;
 }
 0x110f91d2 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110f91d4; continue;
 }
 0x110f91d4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f91e4); f_110f8100(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.ebp); }
  if !cpu.zf { pc = 0x110f91fd; continue; }
  pc = 0x110f91e9; continue;
 }
 0x110f91e9 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110f91f7); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f91fd; continue;
 }
 0x110f91fd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110f927f; continue; }
  pc = 0x110f9207; continue;
 }
 0x110f9207 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110f9228; continue; }
  pc = 0x110f920d; continue;
 }
 0x110f920d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110f921d; continue; }
  pc = 0x110f9214; continue;
 }
 0x110f9214 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f921a); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f921d; continue;
 }
 0x110f921d => {
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f927f; continue;
 }
 0x110f9228 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if !cpu.zf { pc = 0x110f9243; continue; }
  pc = 0x110f9232; continue;
 }
 0x110f9232 => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f923b); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f927f; continue;
 }
 0x110f9243 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f924a; continue; }
  pc = 0x110f9247; continue;
 }
 0x110f9247 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  pc = 0x110f924a; continue;
 }
 0x110f924a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110f9256); f_11139d50(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110f9276; continue; }
  pc = 0x110f9265; continue;
 }
 0x110f9265 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110f9265; continue; }
  pc = 0x110f9276; continue;
 }
 0x110f9276 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f927c); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f927f; continue;
 }
 0x110f927f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110f928f; continue;
 }
 0x110f928f => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179cd0u32; cpu.push(v); }
  cpu.push(0x110f92b8); f_110de100(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f92c3); f_110f82c0(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f92e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f92e0); }
 let mut pc: u32 = 0x110f92e0;
 loop { match pc {
 0x110f92e0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fc10u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f930e); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f934d; continue; }
  pc = 0x110f9326; continue;
 }
 0x110f9326 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f934d; continue; }
  pc = 0x110f932e; continue;
 }
 0x110f932e => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110f9343; continue; }
  pc = 0x110f9333; continue;
 }
 0x110f9333 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9340); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9343; continue;
 }
 0x110f9343 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f934b); f_1109d800(cpu);
  pc = 0x110f9362; continue;
 }
 0x110f934d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f935a); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x110f9362; continue;
 }
 0x110f9362 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f9371); f_1100e900(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f93ac; continue; }
  pc = 0x110f9398; continue;
 }
 0x110f9398 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f93ac; continue; }
  pc = 0x110f939c; continue;
 }
 0x110f939c => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110f93a3); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f93a9); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f93ac; continue;
 }
 0x110f93ac => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f93ec; continue; }
  pc = 0x110f93bf; continue;
 }
 0x110f93bf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110f93e4; continue; }
  pc = 0x110f93d0; continue;
 }
 0x110f93d0 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f93e4; continue; }
  pc = 0x110f93d4; continue;
 }
 0x110f93d4 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f93db); f_1100a5a0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f93e1); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f93e4; continue;
 }
 0x110f93e4 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f93ec; continue;
 }
 0x110f93ec => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f93fa); f_110f82c0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f9437; continue; }
  pc = 0x110f940a; continue;
 }
 0x110f940a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110f9437; continue; }
  pc = 0x110f941b; continue;
 }
 0x110f941b => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9437; continue; }
  pc = 0x110f941f; continue;
 }
 0x110f941f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f942e; continue; }
  pc = 0x110f9425; continue;
 }
 0x110f9425 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f942b); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f942e; continue;
 }
 0x110f942e => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f9434); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f9437; continue;
 }
 0x110f9437 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9450); }
 let mut pc: u32 = 0x110f9450;
 loop { match pc {
 0x110f9450 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fc30u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f947e); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f94bd; continue; }
  pc = 0x110f9496; continue;
 }
 0x110f9496 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f94bd; continue; }
  pc = 0x110f949e; continue;
 }
 0x110f949e => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110f94b3; continue; }
  pc = 0x110f94a3; continue;
 }
 0x110f94a3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f94b0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f94b3; continue;
 }
 0x110f94b3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f94bb); f_1109daa0(cpu);
  pc = 0x110f94cf; continue;
 }
 0x110f94bd => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f94ca); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110f94cf; continue;
 }
 0x110f94cf => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116b780u32; cpu.push(v); }
  cpu.push(0x110f94da); f_110de100(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f94e9); f_1100e900(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f952c; continue; }
  pc = 0x110f9510; continue;
 }
 0x110f9510 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f952c; continue; }
  pc = 0x110f9514; continue;
 }
 0x110f9514 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f9523; continue; }
  pc = 0x110f951a; continue;
 }
 0x110f951a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f9520); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f9523; continue;
 }
 0x110f9523 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9529); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f952c; continue;
 }
 0x110f952c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f956c; continue; }
  pc = 0x110f953f; continue;
 }
 0x110f953f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110f9564; continue; }
  pc = 0x110f9550; continue;
 }
 0x110f9550 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9564; continue; }
  pc = 0x110f9554; continue;
 }
 0x110f9554 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f955b); f_1100a5a0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f9561); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f9564; continue;
 }
 0x110f9564 => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f956c; continue;
 }
 0x110f956c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f957a); f_110f82c0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f95b7; continue; }
  pc = 0x110f958a; continue;
 }
 0x110f958a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110f95b7; continue; }
  pc = 0x110f959b; continue;
 }
 0x110f959b => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f95b7; continue; }
  pc = 0x110f959f; continue;
 }
 0x110f959f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f95ae; continue; }
  pc = 0x110f95a5; continue;
 }
 0x110f95a5 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f95ab); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f95ae; continue;
 }
 0x110f95ae => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f95b4); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f95b7; continue;
 }
 0x110f95b7 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f95d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f95d0); }
 let mut pc: u32 = 0x110f95d0;
 loop { match pc {
 0x110f95d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fc50u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110f95fe); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f963d; continue; }
  pc = 0x110f9616; continue;
 }
 0x110f9616 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110f963d; continue; }
  pc = 0x110f961e; continue;
 }
 0x110f961e => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110f9633; continue; }
  pc = 0x110f9623; continue;
 }
 0x110f9623 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9630); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9633; continue;
 }
 0x110f9633 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f963b); f_1109db90(cpu);
  pc = 0x110f9653; continue;
 }
 0x110f963d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f964a); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110f9653; continue;
 }
 0x110f9653 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x11179cccu32; cpu.push(v); }
  cpu.push(0x110f9663); f_110de100(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f9672); f_1100e900(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110f96b5; continue; }
  pc = 0x110f9699; continue;
 }
 0x110f9699 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110f96b5; continue; }
  pc = 0x110f969d; continue;
 }
 0x110f969d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f96ac; continue; }
  pc = 0x110f96a3; continue;
 }
 0x110f96a3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f96a9); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f96ac; continue;
 }
 0x110f96ac => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f96b2); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f96b5; continue;
 }
 0x110f96b5 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110f96f5; continue; }
  pc = 0x110f96c8; continue;
 }
 0x110f96c8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110f96ed; continue; }
  pc = 0x110f96d9; continue;
 }
 0x110f96d9 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f96ed; continue; }
  pc = 0x110f96dd; continue;
 }
 0x110f96dd => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f96e4); f_1100a5a0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f96ea); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f96ed; continue;
 }
 0x110f96ed => {
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f96f5; continue;
 }
 0x110f96f5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f9703); f_110f82c0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f9740; continue; }
  pc = 0x110f9713; continue;
 }
 0x110f9713 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110f9740; continue; }
  pc = 0x110f9724; continue;
 }
 0x110f9724 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9740; continue; }
  pc = 0x110f9728; continue;
 }
 0x110f9728 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f9737; continue; }
  pc = 0x110f972e; continue;
 }
 0x110f972e => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f9734); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f9737; continue;
 }
 0x110f9737 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110f973d); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110f9740; continue;
 }
 0x110f9740 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9760); }
 let mut pc: u32 = 0x110f9760;
 loop { match pc {
 0x110f9760 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f97a5; continue; }
  pc = 0x110f9775; continue;
 }
 0x110f9775 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f97a5; continue; }
  pc = 0x110f977c; continue;
 }
 0x110f977c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f978f; continue; }
  pc = 0x110f9780; continue;
 }
 0x110f9780 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f978c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f978f; continue;
 }
 0x110f978f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9797); f_1109d800(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f979f); f_110f82c0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f97a5 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f97b1); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f97c1); f_110f82c0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f97d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f97d0); }
 let mut pc: u32 = 0x110f97d0;
 loop { match pc {
 0x110f97d0 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f980e; continue; }
  pc = 0x110f97e6; continue;
 }
 0x110f97e6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f980e; continue; }
  pc = 0x110f97ed; continue;
 }
 0x110f97ed => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9800; continue; }
  pc = 0x110f97f1; continue;
 }
 0x110f97f1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f97fd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9800; continue;
 }
 0x110f9800 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9808); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f9825; continue;
 }
 0x110f980e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f981a); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9825; continue;
 }
 0x110f9825 => {
  cpu.push(0x110f982a); f_11139d6b(cpu);
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110f984c); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9860); }
 let mut pc: u32 = 0x110f9860;
 loop { match pc {
 0x110f9860 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f989e; continue; }
  pc = 0x110f9876; continue;
 }
 0x110f9876 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f989e; continue; }
  pc = 0x110f987d; continue;
 }
 0x110f987d => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9890; continue; }
  pc = 0x110f9881; continue;
 }
 0x110f9881 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f988d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9890; continue;
 }
 0x110f9890 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9898); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f98b5; continue;
 }
 0x110f989e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f98aa); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f98b5; continue;
 }
 0x110f98b5 => {
  cpu.push(0x110f98ba); f_11139d6b(cpu);
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0xcu32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153260u32); cpu.set_st(0, v); }
  cpu.push(0x110f98d6); f_11139dc4(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f98de); f_110f8300(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f98f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f98f0); }
 let mut pc: u32 = 0x110f98f0;
 loop { match pc {
 0x110f98f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f993d; continue; }
  pc = 0x110f9905; continue;
 }
 0x110f9905 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f993d; continue; }
  pc = 0x110f990c; continue;
 }
 0x110f990c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f991f; continue; }
  pc = 0x110f9910; continue;
 }
 0x110f9910 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f991c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f991f; continue;
 }
 0x110f991f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9927); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f9937); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110f993d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9949); f_110a18f0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f9960); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9970); }
 let mut pc: u32 = 0x110f9970;
 loop { match pc {
 0x110f9970 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f99ad; continue; }
  pc = 0x110f9985; continue;
 }
 0x110f9985 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f99ad; continue; }
  pc = 0x110f998c; continue;
 }
 0x110f998c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f999f; continue; }
  pc = 0x110f9990; continue;
 }
 0x110f9990 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f999c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f999f; continue;
 }
 0x110f999f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f99a7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f99c4; continue;
 }
 0x110f99ad => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f99b9); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f99c4; continue;
 }
 0x110f99c4 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f99cb); f_110f8340(cpu);
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110f99da); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f99e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f99e0); }
 let mut pc: u32 = 0x110f99e0;
 loop { match pc {
 0x110f99e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9a1d; continue; }
  pc = 0x110f99f5; continue;
 }
 0x110f99f5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9a1d; continue; }
  pc = 0x110f99fc; continue;
 }
 0x110f99fc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9a0f; continue; }
  pc = 0x110f9a00; continue;
 }
 0x110f9a00 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9a0c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9a0f; continue;
 }
 0x110f9a0f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9a17); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f9a34; continue;
 }
 0x110f9a1d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9a29); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9a34; continue;
 }
 0x110f9a34 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9a3b); f_110f8340(cpu);
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110f9a4a); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9a50); }
 let mut pc: u32 = 0x110f9a50;
 loop { match pc {
 0x110f9a50 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9a8d; continue; }
  pc = 0x110f9a65; continue;
 }
 0x110f9a65 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9a8d; continue; }
  pc = 0x110f9a6c; continue;
 }
 0x110f9a6c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9a7f; continue; }
  pc = 0x110f9a70; continue;
 }
 0x110f9a70 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9a7c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9a7f; continue;
 }
 0x110f9a7f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9a87); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f9aa4; continue;
 }
 0x110f9a8d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9a99); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9aa4; continue;
 }
 0x110f9aa4 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9aab); f_110f8340(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110f9aba); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9ac0); }
 let mut pc: u32 = 0x110f9ac0;
 loop { match pc {
 0x110f9ac0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9afd; continue; }
  pc = 0x110f9ad5; continue;
 }
 0x110f9ad5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9afd; continue; }
  pc = 0x110f9adc; continue;
 }
 0x110f9adc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9aef; continue; }
  pc = 0x110f9ae0; continue;
 }
 0x110f9ae0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9aec); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9aef; continue;
 }
 0x110f9aef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9af7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f9b14; continue;
 }
 0x110f9afd => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9b09); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9b14; continue;
 }
 0x110f9b14 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9b1b); f_110f8340(cpu);
  { let v = cpu.st(0) / cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110f9b2a); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9b30); }
 let mut pc: u32 = 0x110f9b30;
 loop { match pc {
 0x110f9b30 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9b6d; continue; }
  pc = 0x110f9b45; continue;
 }
 0x110f9b45 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9b6d; continue; }
  pc = 0x110f9b4c; continue;
 }
 0x110f9b4c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9b5f; continue; }
  pc = 0x110f9b50; continue;
 }
 0x110f9b50 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9b5c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9b5f; continue;
 }
 0x110f9b5f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9b67); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9b84; continue;
 }
 0x110f9b6d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9b79); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9b84; continue;
 }
 0x110f9b84 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9b8b); f_110f8340(cpu);
  { let v = cpu.st(0) / (cpu.r32(0x10u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.set_st(0, v); }
  cpu.push(0x110f9b94); f_11139dc4(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9b9c); f_110f8300(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9bb0); }
 let mut pc: u32 = 0x110f9bb0;
 loop { match pc {
 0x110f9bb0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9beb; continue; }
  pc = 0x110f9bc5; continue;
 }
 0x110f9bc5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9beb; continue; }
  pc = 0x110f9bcc; continue;
 }
 0x110f9bcc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9bdf; continue; }
  pc = 0x110f9bd0; continue;
 }
 0x110f9bd0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9bdc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9bdf; continue;
 }
 0x110f9bdf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9be7); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110f9bfc; continue;
 }
 0x110f9beb => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9bf7); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110f9bfc; continue;
 }
 0x110f9bfc => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9c03); f_110f82f0(cpu);
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110f9c0e); f_110f8300(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9c20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9c20); }
 let mut pc: u32 = 0x110f9c20;
 loop { match pc {
 0x110f9c20 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9c5d; continue; }
  pc = 0x110f9c35; continue;
 }
 0x110f9c35 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9c5d; continue; }
  pc = 0x110f9c3c; continue;
 }
 0x110f9c3c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9c4f; continue; }
  pc = 0x110f9c40; continue;
 }
 0x110f9c40 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9c4c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9c4f; continue;
 }
 0x110f9c4f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9c57); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f9c74; continue;
 }
 0x110f9c5d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9c69); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9c74; continue;
 }
 0x110f9c74 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9c7b); f_110f8340(cpu);
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153368u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f9c99; continue; }
  pc = 0x110f9c8e; continue;
 }
 0x110f9c8e => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9c96); f_110f9ca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9c99; continue;
 }
 0x110f9c99 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9ca0); }
 let mut pc: u32 = 0x110f9ca0;
 loop { match pc {
 0x110f9ca0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110f9cac); f_110a1850(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110f9cbd; continue; }
  pc = 0x110f9cb0; continue;
 }
 0x110f9cb0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110f9cbd); f_110e96e0(cpu);
  pc = 0x110f9cbd; continue;
 }
 0x110f9cbd => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9cc0); }
 let mut pc: u32 = 0x110f9cc0;
 loop { match pc {
 0x110f9cc0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9cfd; continue; }
  pc = 0x110f9cd5; continue;
 }
 0x110f9cd5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9cfd; continue; }
  pc = 0x110f9cdc; continue;
 }
 0x110f9cdc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9cef; continue; }
  pc = 0x110f9ce0; continue;
 }
 0x110f9ce0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9cec); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9cef; continue;
 }
 0x110f9cef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9cf7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f9d14; continue;
 }
 0x110f9cfd => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9d09); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9d14; continue;
 }
 0x110f9d14 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9d1b); f_110f8340(cpu);
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153368u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110f9d39; continue; }
  pc = 0x110f9d2e; continue;
 }
 0x110f9d2e => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9d36); f_110f9ca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9d39; continue;
 }
 0x110f9d39 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9d40); }
 let mut pc: u32 = 0x110f9d40;
 loop { match pc {
 0x110f9d40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9d7d; continue; }
  pc = 0x110f9d55; continue;
 }
 0x110f9d55 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9d7d; continue; }
  pc = 0x110f9d5c; continue;
 }
 0x110f9d5c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9d6f; continue; }
  pc = 0x110f9d60; continue;
 }
 0x110f9d60 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9d6c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9d6f; continue;
 }
 0x110f9d6f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9d77); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f9d94; continue;
 }
 0x110f9d7d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9d89); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9d94; continue;
 }
 0x110f9d94 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9d9b); f_110f8340(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110f9db1; continue; }
  pc = 0x110f9da6; continue;
 }
 0x110f9da6 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9dae); f_110f9ca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9db1; continue;
 }
 0x110f9db1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9dc0); }
 let mut pc: u32 = 0x110f9dc0;
 loop { match pc {
 0x110f9dc0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9dfd; continue; }
  pc = 0x110f9dd5; continue;
 }
 0x110f9dd5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9dfd; continue; }
  pc = 0x110f9ddc; continue;
 }
 0x110f9ddc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9def; continue; }
  pc = 0x110f9de0; continue;
 }
 0x110f9de0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9dec); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9def; continue;
 }
 0x110f9def => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9df7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f9e14; continue;
 }
 0x110f9dfd => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9e09); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9e14; continue;
 }
 0x110f9e14 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9e1b); f_110f8340(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110f9e31; continue; }
  pc = 0x110f9e26; continue;
 }
 0x110f9e26 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9e2e); f_110f9ca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9e31; continue;
 }
 0x110f9e31 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9e40); }
 let mut pc: u32 = 0x110f9e40;
 loop { match pc {
 0x110f9e40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9e7d; continue; }
  pc = 0x110f9e55; continue;
 }
 0x110f9e55 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9e7d; continue; }
  pc = 0x110f9e5c; continue;
 }
 0x110f9e5c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9e6f; continue; }
  pc = 0x110f9e60; continue;
 }
 0x110f9e60 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9e6c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9e6f; continue;
 }
 0x110f9e6f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9e77); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f9e94; continue;
 }
 0x110f9e7d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9e89); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9e94; continue;
 }
 0x110f9e94 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9e9b); f_110f8340(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110f9eb1; continue; }
  pc = 0x110f9ea6; continue;
 }
 0x110f9ea6 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9eae); f_110f9ca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9eb1; continue;
 }
 0x110f9eb1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9ec0); }
 let mut pc: u32 = 0x110f9ec0;
 loop { match pc {
 0x110f9ec0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9efd; continue; }
  pc = 0x110f9ed5; continue;
 }
 0x110f9ed5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9efd; continue; }
  pc = 0x110f9edc; continue;
 }
 0x110f9edc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9eef; continue; }
  pc = 0x110f9ee0; continue;
 }
 0x110f9ee0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9eec); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9eef; continue;
 }
 0x110f9eef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9ef7); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110f9f14; continue;
 }
 0x110f9efd => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9f09); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110f9f14; continue;
 }
 0x110f9f14 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9f1b); f_110f8340(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x110f9f31; continue; }
  pc = 0x110f9f26; continue;
 }
 0x110f9f26 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9f2e); f_110f9ca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9f31; continue;
 }
 0x110f9f31 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9f40); }
 let mut pc: u32 = 0x110f9f40;
 loop { match pc {
 0x110f9f40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9f79; continue; }
  pc = 0x110f9f55; continue;
 }
 0x110f9f55 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9f79; continue; }
  pc = 0x110f9f5c; continue;
 }
 0x110f9f5c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9f6f; continue; }
  pc = 0x110f9f60; continue;
 }
 0x110f9f60 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9f6c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9f6f; continue;
 }
 0x110f9f6f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9f77); f_1109d800(cpu);
  pc = 0x110f9f8d; continue;
 }
 0x110f9f79 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9f85); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x110f9f8d; continue;
 }
 0x110f9f8d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110f9f95); f_110f81e0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110f9f9b); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110f9fad; continue; }
  pc = 0x110f9fa2; continue;
 }
 0x110f9fa2 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9faa); f_110f9ca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110f9fad; continue;
 }
 0x110f9fad => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110f9fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110f9fc0); }
 let mut pc: u32 = 0x110f9fc0;
 loop { match pc {
 0x110f9fc0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110f9ff9; continue; }
  pc = 0x110f9fd5; continue;
 }
 0x110f9fd5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110f9ff9; continue; }
  pc = 0x110f9fdc; continue;
 }
 0x110f9fdc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110f9fef; continue; }
  pc = 0x110f9fe0; continue;
 }
 0x110f9fe0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110f9fec); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110f9fef; continue;
 }
 0x110f9fef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110f9ff7); f_1109d800(cpu);
  pc = 0x110fa00d; continue;
 }
 0x110f9ff9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa005); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x110fa00d; continue;
 }
 0x110fa00d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa015); f_110f81e0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa01b); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fa02d; continue; }
  pc = 0x110fa022; continue;
 }
 0x110fa022 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa02a); f_110f9ca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110fa02d; continue;
 }
 0x110fa02d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa040); }
 let mut pc: u32 = 0x110fa040;
 loop { match pc {
 0x110fa040 => {
  cpu.push(0x110fa045); f_110f82f0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  cpu.push(0x110fa050); f_110e7760(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fa063; continue; }
  pc = 0x110fa054; continue;
 }
 0x110fa054 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa060); f_110f9ca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110fa063; continue;
 }
 0x110fa063 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa070(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa070); }
 let mut pc: u32 = 0x110fa070;
 loop { match pc {
 0x110fa070 => {
  cpu.push(0x110fa075); f_110f82f0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x112c42f0u32; cpu.ecx = v; }
  cpu.push(0x110fa080); f_110e7760(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fa093; continue; }
  pc = 0x110fa084; continue;
 }
 0x110fa084 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa090); f_110f9ca0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110fa093; continue;
 }
 0x110fa093 => {
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa0a0); }
 let mut pc: u32 = 0x110fa0a0;
 loop { match pc {
 0x110fa0a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110fa0d9; continue; }
  pc = 0x110fa0b5; continue;
 }
 0x110fa0b5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa0d9; continue; }
  pc = 0x110fa0bc; continue;
 }
 0x110fa0bc => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa0cf; continue; }
  pc = 0x110fa0c0; continue;
 }
 0x110fa0c0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa0cc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa0cf; continue;
 }
 0x110fa0cf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa0d7); f_1109d800(cpu);
  pc = 0x110fa0ed; continue;
 }
 0x110fa0d9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa0e5); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  pc = 0x110fa0ed; continue;
 }
 0x110fa0ed => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1118fd24u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969f4u32); cpu.push(0x110fa0fb); cpu.call(t);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa109); f_110f82c0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa110); }
 let mut pc: u32 = 0x110fa110;
 loop { match pc {
 0x110fa110 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110fa15b; continue; }
  pc = 0x110fa128; continue;
 }
 0x110fa128 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa15b; continue; }
  pc = 0x110fa12f; continue;
 }
 0x110fa12f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa142; continue; }
  pc = 0x110fa133; continue;
 }
 0x110fa133 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa13f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa142; continue;
 }
 0x110fa142 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa14f); f_1109dc90(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  pc = 0x110fa17b; continue;
 }
 0x110fa15b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa167); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fa17b; continue;
 }
 0x110fa17b => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110fa18f); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa1a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa1a0); }
 let mut pc: u32 = 0x110fa1a0;
 loop { match pc {
 0x110fa1a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa1b2); f_110f8420(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fa20f; continue; }
  pc = 0x110fa1d6; continue;
 }
 0x110fa1d6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa20f; continue; }
  pc = 0x110fa1dd; continue;
 }
 0x110fa1dd => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa1f0; continue; }
  pc = 0x110fa1e1; continue;
 }
 0x110fa1e1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa1ed); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa1f0; continue;
 }
 0x110fa1f0 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x110fa1fd); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x110fa237; continue;
 }
 0x110fa20f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa21b); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fa237; continue;
 }
 0x110fa237 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa27f); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa290); }
 let mut pc: u32 = 0x110fa290;
 loop { match pc {
 0x110fa290 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa2a2); f_110f8420(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fa2ff; continue; }
  pc = 0x110fa2c6; continue;
 }
 0x110fa2c6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa2ff; continue; }
  pc = 0x110fa2cd; continue;
 }
 0x110fa2cd => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa2e0; continue; }
  pc = 0x110fa2d1; continue;
 }
 0x110fa2d1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa2dd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa2e0; continue;
 }
 0x110fa2e0 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x110fa2ed); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x110fa327; continue;
 }
 0x110fa2ff => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa30b); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fa327; continue;
 }
 0x110fa327 => {
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa36f); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa380); }
 let mut pc: u32 = 0x110fa380;
 loop { match pc {
 0x110fa380 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa392); f_110f8420(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fa3da; continue; }
  pc = 0x110fa3b6; continue;
 }
 0x110fa3b6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa3da; continue; }
  pc = 0x110fa3bd; continue;
 }
 0x110fa3bd => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa3d0; continue; }
  pc = 0x110fa3c1; continue;
 }
 0x110fa3c1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa3cd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa3d0; continue;
 }
 0x110fa3d0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa3d8); f_1109db90(cpu);
  pc = 0x110fa3ef; continue;
 }
 0x110fa3da => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa3e6); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fa3ef; continue;
 }
 0x110fa3ef => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa433); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa440); }
 let mut pc: u32 = 0x110fa440;
 loop { match pc {
 0x110fa440 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa450); f_110f8420(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(2); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(3); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.set_st(2, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x110fa4b7; continue; }
  pc = 0x110fa493; continue;
 }
 0x110fa493 => {
  { let v = cpu.rf32(0x11153204u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110fa4b7; continue;
 }
 0x110fa4b7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fa4d9); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa4e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa4e0); }
 let mut pc: u32 = 0x110fa4e0;
 loop { match pc {
 0x110fa4e0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110fa52f; continue; }
  pc = 0x110fa4f8; continue;
 }
 0x110fa4f8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa52f; continue; }
  pc = 0x110fa4ff; continue;
 }
 0x110fa4ff => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa512; continue; }
  pc = 0x110fa503; continue;
 }
 0x110fa503 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa50f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa512; continue;
 }
 0x110fa512 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa51f); f_1109dc90(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  pc = 0x110fa553; continue;
 }
 0x110fa52f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa53b); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fa553; continue;
 }
 0x110fa553 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa55f); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa570); }
 let mut pc: u32 = 0x110fa570;
 loop { match pc {
 0x110fa570 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110fa5bf; continue; }
  pc = 0x110fa588; continue;
 }
 0x110fa588 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa5bf; continue; }
  pc = 0x110fa58f; continue;
 }
 0x110fa58f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa5a2; continue; }
  pc = 0x110fa593; continue;
 }
 0x110fa593 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa59f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa5a2; continue;
 }
 0x110fa5a2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa5af); f_1109dc90(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  pc = 0x110fa5e3; continue;
 }
 0x110fa5bf => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa5cb); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x110fa5e3; continue;
 }
 0x110fa5e3 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa5ef); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa600); }
 let mut pc: u32 = 0x110fa600;
 loop { match pc {
 0x110fa600 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110fa660; continue; }
  pc = 0x110fa618; continue;
 }
 0x110fa618 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa660; continue; }
  pc = 0x110fa61f; continue;
 }
 0x110fa61f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa632; continue; }
  pc = 0x110fa623; continue;
 }
 0x110fa623 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa62f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa632; continue;
 }
 0x110fa632 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa63f); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa657); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fa660 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa66c); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa68f); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa6a0); }
 let mut pc: u32 = 0x110fa6a0;
 loop { match pc {
 0x110fa6a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa6b2); f_110f8420(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fa706; continue; }
  pc = 0x110fa6e2; continue;
 }
 0x110fa6e2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa706; continue; }
  pc = 0x110fa6e9; continue;
 }
 0x110fa6e9 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa6fc; continue; }
  pc = 0x110fa6ed; continue;
 }
 0x110fa6ed => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa6f9); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa6fc; continue;
 }
 0x110fa6fc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa704); f_1109db90(cpu);
  pc = 0x110fa71b; continue;
 }
 0x110fa706 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa712); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fa71b; continue;
 }
 0x110fa71b => {
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa73f); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa750); }
 let mut pc: u32 = 0x110fa750;
 loop { match pc {
 0x110fa750 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa762); f_110f8420(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fa7b4; continue; }
  pc = 0x110fa790; continue;
 }
 0x110fa790 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa7b4; continue; }
  pc = 0x110fa797; continue;
 }
 0x110fa797 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa7aa; continue; }
  pc = 0x110fa79b; continue;
 }
 0x110fa79b => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa7a7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa7aa; continue;
 }
 0x110fa7aa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa7b2); f_1109db90(cpu);
  pc = 0x110fa7c9; continue;
 }
 0x110fa7b4 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa7c0); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fa7c9; continue;
 }
 0x110fa7c9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa7ed); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa800); }
 let mut pc: u32 = 0x110fa800;
 loop { match pc {
 0x110fa800 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa812); f_110f8420(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fa862; continue; }
  pc = 0x110fa83e; continue;
 }
 0x110fa83e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa862; continue; }
  pc = 0x110fa845; continue;
 }
 0x110fa845 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa858; continue; }
  pc = 0x110fa849; continue;
 }
 0x110fa849 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa855); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa858; continue;
 }
 0x110fa858 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa860); f_1109db90(cpu);
  pc = 0x110fa877; continue;
 }
 0x110fa862 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa86e); f_110a18f0(cpu);
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fa877; continue;
 }
 0x110fa877 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa89b); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa8b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa8b0); }
 let mut pc: u32 = 0x110fa8b0;
 loop { match pc {
 0x110fa8b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110fa901; continue; }
  pc = 0x110fa8c8; continue;
 }
 0x110fa8c8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fa901; continue; }
  pc = 0x110fa8cf; continue;
 }
 0x110fa8cf => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa8e2; continue; }
  pc = 0x110fa8d3; continue;
 }
 0x110fa8d3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa8df); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa8e2; continue;
 }
 0x110fa8e2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa8ef); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110fa929; continue;
 }
 0x110fa901 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa90d); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fa929; continue;
 }
 0x110fa929 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fa939); f_110f8420(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110fa94a); f_110dd3e0(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x11153380u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110fa9a5; continue; }
  pc = 0x110fa95a; continue;
 }
 0x110fa95a => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110fa96a); f_110dd3e0(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x11153380u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110fa9a5; continue; }
  pc = 0x110fa97a; continue;
 }
 0x110fa97a => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110fa98a); f_110dd3e0(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x11153380u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110fa9a5; continue; }
  pc = 0x110fa99a; continue;
 }
 0x110fa99a => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fa9a2); f_110f9ca0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa9a5; continue;
 }
 0x110fa9a5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fa9b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fa9b0); }
 let mut pc: u32 = 0x110fa9b0;
 loop { match pc {
 0x110fa9b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110faa01; continue; }
  pc = 0x110fa9c8; continue;
 }
 0x110fa9c8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110faa01; continue; }
  pc = 0x110fa9cf; continue;
 }
 0x110fa9cf => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fa9e2; continue; }
  pc = 0x110fa9d3; continue;
 }
 0x110fa9d3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fa9df); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fa9e2; continue;
 }
 0x110fa9e2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fa9ef); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110faa29; continue;
 }
 0x110faa01 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110faa0d); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110faa29; continue;
 }
 0x110faa29 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110faa39); f_110f8420(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110faa4a); f_110dd3e0(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x11153380u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110faa9a; continue; }
  pc = 0x110faa5a; continue;
 }
 0x110faa5a => {
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110faa6a); f_110dd3e0(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x11153380u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110faa9a; continue; }
  pc = 0x110faa7a; continue;
 }
 0x110faa7a => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110faa8a); f_110dd3e0(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x11153380u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110faaa5; continue; }
  pc = 0x110faa9a; continue;
 }
 0x110faa9a => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110faaa2); f_110f9ca0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110faaa5; continue;
 }
 0x110faaa5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110faab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110faab0); }
 let mut pc: u32 = 0x110faab0;
 loop { match pc {
 0x110faab0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110faaff; continue; }
  pc = 0x110faac3; continue;
 }
 0x110faac3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110faaff; continue; }
  pc = 0x110faacb; continue;
 }
 0x110faacb => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110faae0; continue; }
  pc = 0x110faad0; continue;
 }
 0x110faad0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110faadd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110faae0; continue;
 }
 0x110faae0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110faaed); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110fab28; continue;
 }
 0x110faaff => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fab0c); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110fab28; continue;
 }
 0x110fab28 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fab75; continue; }
  pc = 0x110fab38; continue;
 }
 0x110fab38 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fab75; continue; }
  pc = 0x110fab3f; continue;
 }
 0x110fab3f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fab53; continue; }
  pc = 0x110fab43; continue;
 }
 0x110fab43 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fab50); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fab53; continue;
 }
 0x110fab53 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x110fab63); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x110fab9d; continue;
 }
 0x110fab75 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fab81); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fab9d; continue;
 }
 0x110fab9d => {
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110fabc8); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fabe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fabe0); }
 let mut pc: u32 = 0x110fabe0;
 loop { match pc {
 0x110fabe0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110fac31; continue; }
  pc = 0x110fabf8; continue;
 }
 0x110fabf8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fac31; continue; }
  pc = 0x110fabff; continue;
 }
 0x110fabff => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fac12; continue; }
  pc = 0x110fac03; continue;
 }
 0x110fac03 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fac0f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fac12; continue;
 }
 0x110fac12 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fac1f); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110fac59; continue;
 }
 0x110fac31 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fac3d); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fac59; continue;
 }
 0x110fac59 => {
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110fac86); f_110f8350(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fac90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fac90); }
 let mut pc: u32 = 0x110fac90;
 loop { match pc {
 0x110fac90 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110facdf; continue; }
  pc = 0x110faca3; continue;
 }
 0x110faca3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110facdf; continue; }
  pc = 0x110facab; continue;
 }
 0x110facab => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110facc0; continue; }
  pc = 0x110facb0; continue;
 }
 0x110facb0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110facbd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110facc0; continue;
 }
 0x110facc0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110faccd); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110fad08; continue;
 }
 0x110facdf => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110facec); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110fad08; continue;
 }
 0x110fad08 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fad55; continue; }
  pc = 0x110fad18; continue;
 }
 0x110fad18 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fad55; continue; }
  pc = 0x110fad1f; continue;
 }
 0x110fad1f => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fad33; continue; }
  pc = 0x110fad23; continue;
 }
 0x110fad23 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fad30); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fad33; continue;
 }
 0x110fad33 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x110fad43); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x110fad7d; continue;
 }
 0x110fad55 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fad61); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fad7d; continue;
 }
 0x110fad7d => {
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x30u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x2cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110fade3); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fadf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fadf0); }
 let mut pc: u32 = 0x110fadf0;
 loop { match pc {
 0x110fadf0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fae59; continue; }
  pc = 0x110fae20; continue;
 }
 0x110fae20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fae59; continue; }
  pc = 0x110fae27; continue;
 }
 0x110fae27 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fae3a; continue; }
  pc = 0x110fae2b; continue;
 }
 0x110fae2b => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fae37); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fae3a; continue;
 }
 0x110fae3a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fae47); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110fae81; continue;
 }
 0x110fae59 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fae65); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110fae81; continue;
 }
 0x110fae81 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce594u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x110faf0d; continue; }
  pc = 0x110faee1; continue;
 }
 0x110faee1 => {
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce58cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce588u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110faf0d; continue;
 }
 0x110faf0d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x110faf2d); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110faf40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110faf40); }
 let mut pc: u32 = 0x110faf40;
 loop { match pc {
 0x110faf40 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fafa9; continue; }
  pc = 0x110faf70; continue;
 }
 0x110faf70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fafa9; continue; }
  pc = 0x110faf77; continue;
 }
 0x110faf77 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110faf8a; continue; }
  pc = 0x110faf7b; continue;
 }
 0x110faf7b => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110faf87); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110faf8a; continue;
 }
 0x110faf8a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110faf97); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110fafd1; continue;
 }
 0x110fafa9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fafb5); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110fafd1; continue;
 }
 0x110fafd1 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce594u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x110fb07f; continue; }
  pc = 0x110fb031; continue;
 }
 0x110fb031 => {
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce588u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce58cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110fb07f; continue;
 }
 0x110fb07f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x110fb09f); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb0b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb0b0); }
 let mut pc: u32 = 0x110fb0b0;
 loop { match pc {
 0x110fb0b0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fb119; continue; }
  pc = 0x110fb0e0; continue;
 }
 0x110fb0e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fb119; continue; }
  pc = 0x110fb0e7; continue;
 }
 0x110fb0e7 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fb0fa; continue; }
  pc = 0x110fb0eb; continue;
 }
 0x110fb0eb => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fb0f7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fb0fa; continue;
 }
 0x110fb0fa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fb107); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110fb141; continue;
 }
 0x110fb119 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fb125); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110fb141; continue;
 }
 0x110fb141 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce580u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce584u32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce588u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce58cu32, v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153238u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { cpu.c2 = false; let v = cpu.st(0).sin(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce590u32, v); cpu.fpop(); }
  { cpu.c2 = false; let v = cpu.st(0).cos(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x112ce594u32, v); cpu.fpop(); }
  if cpu.zf { pc = 0x110fb1ef; continue; }
  pc = 0x110fb1a1; continue;
 }
 0x110fb1a1 => {
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce588u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce580u32); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x112ce590u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce584u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x112ce594u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x112ce58cu32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110fb1ef; continue;
 }
 0x110fb1ef => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x110fb20f); f_110f83a0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb220); }
 let mut pc: u32 = 0x110fb220;
 loop { match pc {
 0x110fb220 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110fb283; continue; }
  pc = 0x110fb235; continue;
 }
 0x110fb235 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fb283; continue; }
  pc = 0x110fb23c; continue;
 }
 0x110fb23c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fb24f; continue; }
  pc = 0x110fb240; continue;
 }
 0x110fb240 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fb24c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fb24f; continue;
 }
 0x110fb24f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fb257); f_1109df30(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fb27d; continue; }
  pc = 0x110fb25b; continue;
 }
 0x110fb25b => {
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fb27d; continue; }
  pc = 0x110fb267; continue;
 }
 0x110fb267 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111844f0u32; cpu.push(v); }
  cpu.push(0x110fb272); f_110de100(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fb27d); f_110f82c0(cpu);
  pc = 0x110fb27d; continue;
 }
 0x110fb27d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fb283 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fb28f); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb2a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb2a0); }
 let mut pc: u32 = 0x110fb2a0;
 loop { match pc {
 0x110fb2a0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fb2ae); f_111251a0(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fb2b9); f_1102e450(cpu);
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fb2c4); f_1102dec0(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fb2cf); f_1102e450(cpu);
  { let v: u32 = cpu.add32(cpu.esi, 0x14u32); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110fb2da); f_1102df40(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb2e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb2e0); }
 let mut pc: u32 = 0x110fb2e0;
 loop { match pc {
 0x110fb2e0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fc6bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fb311; continue; }
  pc = 0x110fb306; continue;
 }
 0x110fb306 => {
  cpu.push(0x110fb30b); f_11029770(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fb316; continue;
 }
 0x110fb311 => {
  cpu.push(0x110fb316); f_110f85f0(cpu);
  pc = 0x110fb316; continue;
 }
 0x110fb316 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fb322); f_1102dec0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x110fb38c; continue; }
  pc = 0x110fb32f; continue;
 }
 0x110fb32f => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x110fb330; continue;
 }
 0x110fb330 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fb343; continue; }
  pc = 0x110fb337; continue;
 }
 0x110fb337 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fb33f); f_110f8c20(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110fb37a; continue;
 }
 0x110fb343 => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x110fb34a); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fb366; continue; }
  pc = 0x110fb35d; continue;
 }
 0x110fb35d => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110fb364); f_110f7ec0(cpu);
  pc = 0x110fb368; continue;
 }
 0x110fb366 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110fb368; continue;
 }
 0x110fb368 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x110fb37a); f_110f8650(cpu);
  pc = 0x110fb37a; continue;
 }
 0x110fb37a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110fb382); f_1102e890(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fb330; continue; }
  pc = 0x110fb38b; continue;
 }
 0x110fb38b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x110fb38c; continue;
 }
 0x110fb38c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb3a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb3a0); }
 let mut pc: u32 = 0x110fb3a0;
 loop { match pc {
 0x110fb3a0 => {
  cpu.push(0x110fb3a5); f_110fb3b0(cpu);
  pc = 0x110fb3e0; continue;
 }
 0x110fb3e0 => {
  { let v = 0x110fb3f0u32; cpu.push(v); }
  cpu.push(0x110fb3ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb3b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb3b0); }
 let mut pc: u32 = 0x110fb3b0;
 loop { match pc {
 0x110fb3b0 => {
  { let v = 0x1118fd24u32; cpu.push(v); }
  { let v = 0x1118fd24u32; cpu.push(v); }
  { let v = 0x1118fd24u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111845f8u32; cpu.push(v); }
  { let v: u32 = 0x112c7ad0u32; cpu.ecx = v; }
  cpu.push(0x110fb3d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb3f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb3f0); }
 let mut pc: u32 = 0x110fb3f0;
 loop { match pc {
 0x110fb3f0 => {
  { let v: u32 = 0x112c7ad0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb400); }
 let mut pc: u32 = 0x110fb400;
 loop { match pc {
 0x110fb400 => {
  cpu.push(0x110fb405); f_110fb410(cpu);
  pc = 0x110fb440; continue;
 }
 0x110fb440 => {
  { let v = 0x110fb450u32; cpu.push(v); }
  cpu.push(0x110fb44a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb410); }
 let mut pc: u32 = 0x110fb410;
 loop { match pc {
 0x110fb410 => {
  { let v = 0x11184610u32; cpu.push(v); }
  { let v = 0x1117d880u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184608u32; cpu.push(v); }
  { let v: u32 = 0x112c7568u32; cpu.ecx = v; }
  cpu.push(0x110fb430); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb450); }
 let mut pc: u32 = 0x110fb450;
 loop { match pc {
 0x110fb450 => {
  { let v: u32 = 0x112c7568u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb460); }
 let mut pc: u32 = 0x110fb460;
 loop { match pc {
 0x110fb460 => {
  cpu.push(0x110fb465); f_110fb470(cpu);
  pc = 0x110fb4a0; continue;
 }
 0x110fb4a0 => {
  { let v = 0x110fb4b0u32; cpu.push(v); }
  cpu.push(0x110fb4aa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb470); }
 let mut pc: u32 = 0x110fb470;
 loop { match pc {
 0x110fb470 => {
  { let v = 0x11184644u32; cpu.push(v); }
  { let v = 0x1117d880u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184638u32; cpu.push(v); }
  { let v: u32 = 0x112c79e0u32; cpu.ecx = v; }
  cpu.push(0x110fb490); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb4b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb4b0); }
 let mut pc: u32 = 0x110fb4b0;
 loop { match pc {
 0x110fb4b0 => {
  { let v: u32 = 0x112c79e0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb4c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb4c0); }
 let mut pc: u32 = 0x110fb4c0;
 loop { match pc {
 0x110fb4c0 => {
  cpu.push(0x110fb4c5); f_110fb4d0(cpu);
  pc = 0x110fb500; continue;
 }
 0x110fb500 => {
  { let v = 0x110fb510u32; cpu.push(v); }
  cpu.push(0x110fb50a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb4d0); }
 let mut pc: u32 = 0x110fb4d0;
 loop { match pc {
 0x110fb4d0 => {
  { let v = 0x11184684u32; cpu.push(v); }
  { let v = 0x1117d880u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118467cu32; cpu.push(v); }
  { let v: u32 = 0x112c7658u32; cpu.ecx = v; }
  cpu.push(0x110fb4f0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb510(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb510); }
 let mut pc: u32 = 0x110fb510;
 loop { match pc {
 0x110fb510 => {
  { let v: u32 = 0x112c7658u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb520); }
 let mut pc: u32 = 0x110fb520;
 loop { match pc {
 0x110fb520 => {
  cpu.push(0x110fb525); f_110fb530(cpu);
  pc = 0x110fb560; continue;
 }
 0x110fb560 => {
  { let v = 0x110fb570u32; cpu.push(v); }
  cpu.push(0x110fb56a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb530); }
 let mut pc: u32 = 0x110fb530;
 loop { match pc {
 0x110fb530 => {
  { let v = 0x111846d8u32; cpu.push(v); }
  { let v = 0x111846c8u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111846bcu32; cpu.push(v); }
  { let v: u32 = 0x112c77a0u32; cpu.ecx = v; }
  cpu.push(0x110fb550); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb570(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb570); }
 let mut pc: u32 = 0x110fb570;
 loop { match pc {
 0x110fb570 => {
  { let v: u32 = 0x112c77a0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb580); }
 let mut pc: u32 = 0x110fb580;
 loop { match pc {
 0x110fb580 => {
  cpu.push(0x110fb585); f_110fb590(cpu);
  pc = 0x110fb5c0; continue;
 }
 0x110fb5c0 => {
  { let v = 0x110fb5d0u32; cpu.push(v); }
  cpu.push(0x110fb5ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb590(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb590); }
 let mut pc: u32 = 0x110fb590;
 loop { match pc {
 0x110fb590 => {
  { let v = 0x11184720u32; cpu.push(v); }
  { let v = 0x1118470cu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184704u32; cpu.push(v); }
  { let v: u32 = 0x112c7990u32; cpu.ecx = v; }
  cpu.push(0x110fb5b0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb5d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb5d0); }
 let mut pc: u32 = 0x110fb5d0;
 loop { match pc {
 0x110fb5d0 => {
  { let v: u32 = 0x112c7990u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb5e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb5e0); }
 let mut pc: u32 = 0x110fb5e0;
 loop { match pc {
 0x110fb5e0 => {
  cpu.push(0x110fb5e5); f_110fb5f0(cpu);
  pc = 0x110fb620; continue;
 }
 0x110fb620 => {
  { let v = 0x110fb630u32; cpu.push(v); }
  cpu.push(0x110fb62a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb5f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb5f0); }
 let mut pc: u32 = 0x110fb5f0;
 loop { match pc {
 0x110fb5f0 => {
  { let v = 0x11184754u32; cpu.push(v); }
  { let v = 0x111795c8u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1118474cu32; cpu.push(v); }
  { let v: u32 = 0x112c7d30u32; cpu.ecx = v; }
  cpu.push(0x110fb610); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb630(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb630); }
 let mut pc: u32 = 0x110fb630;
 loop { match pc {
 0x110fb630 => {
  { let v: u32 = 0x112c7d30u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb640); }
 let mut pc: u32 = 0x110fb640;
 loop { match pc {
 0x110fb640 => {
  cpu.push(0x110fb645); f_110fb650(cpu);
  pc = 0x110fb680; continue;
 }
 0x110fb680 => {
  { let v = 0x110fb690u32; cpu.push(v); }
  cpu.push(0x110fb68a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb650); }
 let mut pc: u32 = 0x110fb650;
 loop { match pc {
 0x110fb650 => {
  { let v = 0x111847a0u32; cpu.push(v); }
  { let v = 0x11184794u32; cpu.push(v); }
  { let v = 0x11184790u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184788u32; cpu.push(v); }
  { let v: u32 = 0x112c7890u32; cpu.ecx = v; }
  cpu.push(0x110fb670); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb690); }
 let mut pc: u32 = 0x110fb690;
 loop { match pc {
 0x110fb690 => {
  { let v: u32 = 0x112c7890u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb6a0); }
 let mut pc: u32 = 0x110fb6a0;
 loop { match pc {
 0x110fb6a0 => {
  cpu.push(0x110fb6a5); f_110fb6b0(cpu);
  pc = 0x110fb6e0; continue;
 }
 0x110fb6e0 => {
  { let v = 0x110fb6f0u32; cpu.push(v); }
  cpu.push(0x110fb6ea); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb6b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb6b0); }
 let mut pc: u32 = 0x110fb6b0;
 loop { match pc {
 0x110fb6b0 => {
  { let v = 0x111847c8u32; cpu.push(v); }
  { let v = 0x11184794u32; cpu.push(v); }
  { let v = 0x11184790u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111847c0u32; cpu.push(v); }
  { let v: u32 = 0x112c7ce0u32; cpu.ecx = v; }
  cpu.push(0x110fb6d0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb6f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb6f0); }
 let mut pc: u32 = 0x110fb6f0;
 loop { match pc {
 0x110fb6f0 => {
  { let v: u32 = 0x112c7ce0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb700); }
 let mut pc: u32 = 0x110fb700;
 loop { match pc {
 0x110fb700 => {
  cpu.push(0x110fb705); f_110fb710(cpu);
  pc = 0x110fb740; continue;
 }
 0x110fb740 => {
  { let v = 0x110fb750u32; cpu.push(v); }
  cpu.push(0x110fb74a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb710); }
 let mut pc: u32 = 0x110fb710;
 loop { match pc {
 0x110fb710 => {
  { let v = 0x111847e8u32; cpu.push(v); }
  { let v = 0x11184794u32; cpu.push(v); }
  { let v = 0x11184790u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11179494u32; cpu.push(v); }
  { let v: u32 = 0x112c7dd0u32; cpu.ecx = v; }
  cpu.push(0x110fb730); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb750); }
 let mut pc: u32 = 0x110fb750;
 loop { match pc {
 0x110fb750 => {
  { let v: u32 = 0x112c7dd0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb760); }
 let mut pc: u32 = 0x110fb760;
 loop { match pc {
 0x110fb760 => {
  cpu.push(0x110fb765); f_110fb770(cpu);
  pc = 0x110fb7a0; continue;
 }
 0x110fb7a0 => {
  { let v = 0x110fb7b0u32; cpu.push(v); }
  cpu.push(0x110fb7aa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb770(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb770); }
 let mut pc: u32 = 0x110fb770;
 loop { match pc {
 0x110fb770 => {
  { let v = 0x11184828u32; cpu.push(v); }
  { let v = 0x1116c674u32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11178804u32; cpu.push(v); }
  { let v: u32 = 0x112c7518u32; cpu.ecx = v; }
  cpu.push(0x110fb790); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb7b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb7b0); }
 let mut pc: u32 = 0x110fb7b0;
 loop { match pc {
 0x110fb7b0 => {
  { let v: u32 = 0x112c7518u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb7c0); }
 let mut pc: u32 = 0x110fb7c0;
 loop { match pc {
 0x110fb7c0 => {
  cpu.push(0x110fb7c5); f_110fb7d0(cpu);
  pc = 0x110fb800; continue;
 }
 0x110fb800 => {
  { let v = 0x110fb810u32; cpu.push(v); }
  cpu.push(0x110fb80a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb7d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb7d0); }
 let mut pc: u32 = 0x110fb7d0;
 loop { match pc {
 0x110fb7d0 => {
  { let v = 0x11184850u32; cpu.push(v); }
  { let v = 0x1116e1acu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e1acu32; cpu.push(v); }
  { let v: u32 = 0x112c75b8u32; cpu.ecx = v; }
  cpu.push(0x110fb7f0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb810); }
 let mut pc: u32 = 0x110fb810;
 loop { match pc {
 0x110fb810 => {
  { let v: u32 = 0x112c75b8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb820); }
 let mut pc: u32 = 0x110fb820;
 loop { match pc {
 0x110fb820 => {
  cpu.push(0x110fb825); f_110fb830(cpu);
  pc = 0x110fb860; continue;
 }
 0x110fb860 => {
  { let v = 0x110fb870u32; cpu.push(v); }
  cpu.push(0x110fb86a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb830); }
 let mut pc: u32 = 0x110fb830;
 loop { match pc {
 0x110fb830 => {
  { let v = 0x11184898u32; cpu.push(v); }
  { let v = 0x1118488cu32; cpu.push(v); }
  { let v = 0x1116b27cu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184880u32; cpu.push(v); }
  { let v: u32 = 0x112c7b70u32; cpu.ecx = v; }
  cpu.push(0x110fb850); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb870); }
 let mut pc: u32 = 0x110fb870;
 loop { match pc {
 0x110fb870 => {
  { let v: u32 = 0x112c7b70u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb880); }
 let mut pc: u32 = 0x110fb880;
 loop { match pc {
 0x110fb880 => {
  cpu.push(0x110fb885); f_110fb890(cpu);
  pc = 0x110fb8b0; continue;
 }
 0x110fb8b0 => {
  { let v = 0x110fb8c0u32; cpu.push(v); }
  cpu.push(0x110fb8ba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb890); }
 let mut pc: u32 = 0x110fb890;
 loop { match pc {
 0x110fb890 => {
  { let v = 0x111848d0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111848c4u32; cpu.push(v); }
  { let v: u32 = 0x112c7750u32; cpu.ecx = v; }
  cpu.push(0x110fb8aa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb8c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb8c0); }
 let mut pc: u32 = 0x110fb8c0;
 loop { match pc {
 0x110fb8c0 => {
  { let v: u32 = 0x112c7750u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb8d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb8d0); }
 let mut pc: u32 = 0x110fb8d0;
 loop { match pc {
 0x110fb8d0 => {
  cpu.push(0x110fb8d5); f_110fb8e0(cpu);
  pc = 0x110fb900; continue;
 }
 0x110fb900 => {
  { let v = 0x110fb910u32; cpu.push(v); }
  cpu.push(0x110fb90a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb8e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb8e0); }
 let mut pc: u32 = 0x110fb8e0;
 loop { match pc {
 0x110fb8e0 => {
  { let v = 0x111848f8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11177000u32; cpu.push(v); }
  { let v: u32 = 0x112c7608u32; cpu.ecx = v; }
  cpu.push(0x110fb8fa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb910); }
 let mut pc: u32 = 0x110fb910;
 loop { match pc {
 0x110fb910 => {
  { let v: u32 = 0x112c7608u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb920); }
 let mut pc: u32 = 0x110fb920;
 loop { match pc {
 0x110fb920 => {
  cpu.push(0x110fb925); f_110fb930(cpu);
  pc = 0x110fb960; continue;
 }
 0x110fb960 => {
  { let v = 0x110fb970u32; cpu.push(v); }
  cpu.push(0x110fb96a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb930); }
 let mut pc: u32 = 0x110fb930;
 loop { match pc {
 0x110fb930 => {
  { let v = 0x11184984u32; cpu.push(v); }
  { let v = 0x11184928u32; cpu.push(v); }
  { let v = 0x1116d3f8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184920u32; cpu.push(v); }
  { let v: u32 = 0x112c7e20u32; cpu.ecx = v; }
  cpu.push(0x110fb950); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb970); }
 let mut pc: u32 = 0x110fb970;
 loop { match pc {
 0x110fb970 => {
  { let v: u32 = 0x112c7e20u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb980); }
 let mut pc: u32 = 0x110fb980;
 loop { match pc {
 0x110fb980 => {
  cpu.push(0x110fb985); f_110fb990(cpu);
  pc = 0x110fb9c0; continue;
 }
 0x110fb9c0 => {
  { let v = 0x110fb9d0u32; cpu.push(v); }
  cpu.push(0x110fb9ca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb990); }
 let mut pc: u32 = 0x110fb990;
 loop { match pc {
 0x110fb990 => {
  { let v = 0x111849c4u32; cpu.push(v); }
  { let v = 0x11184928u32; cpu.push(v); }
  { let v = 0x1116d3f8u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111849b4u32; cpu.push(v); }
  { let v: u32 = 0x112c7a30u32; cpu.ecx = v; }
  cpu.push(0x110fb9b0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb9d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb9d0); }
 let mut pc: u32 = 0x110fb9d0;
 loop { match pc {
 0x110fb9d0 => {
  { let v: u32 = 0x112c7a30u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb9e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb9e0); }
 let mut pc: u32 = 0x110fb9e0;
 loop { match pc {
 0x110fb9e0 => {
  cpu.push(0x110fb9e5); f_110fb9f0(cpu);
  pc = 0x110fba10; continue;
 }
 0x110fba10 => {
  { let v = 0x110fba20u32; cpu.push(v); }
  cpu.push(0x110fba1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fb9f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fb9f0); }
 let mut pc: u32 = 0x110fb9f0;
 loop { match pc {
 0x110fb9f0 => {
  { let v = 0x11184a0cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111849f8u32; cpu.push(v); }
  { let v: u32 = 0x112c7d80u32; cpu.ecx = v; }
  cpu.push(0x110fba0a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fba20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fba20); }
 let mut pc: u32 = 0x110fba20;
 loop { match pc {
 0x110fba20 => {
  { let v: u32 = 0x112c7d80u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fba30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fba30); }
 let mut pc: u32 = 0x110fba30;
 loop { match pc {
 0x110fba30 => {
  cpu.push(0x110fba35); f_110fba40(cpu);
  pc = 0x110fba70; continue;
 }
 0x110fba70 => {
  { let v = 0x110fba80u32; cpu.push(v); }
  cpu.push(0x110fba7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fba40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fba40); }
 let mut pc: u32 = 0x110fba40;
 loop { match pc {
 0x110fba40 => {
  { let v = 0x11184a50u32; cpu.push(v); }
  { let v = 0x11184a34u32; cpu.push(v); }
  { let v = 0x11184a30u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184a28u32; cpu.push(v); }
  { let v: u32 = 0x112c77f0u32; cpu.ecx = v; }
  cpu.push(0x110fba60); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fba80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fba80); }
 let mut pc: u32 = 0x110fba80;
 loop { match pc {
 0x110fba80 => {
  { let v: u32 = 0x112c77f0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fba90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fba90); }
 let mut pc: u32 = 0x110fba90;
 loop { match pc {
 0x110fba90 => {
  cpu.push(0x110fba95); f_110fbaa0(cpu);
  pc = 0x110fbac0; continue;
 }
 0x110fbac0 => {
  { let v = 0x110fbad0u32; cpu.push(v); }
  cpu.push(0x110fbaca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbaa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbaa0); }
 let mut pc: u32 = 0x110fbaa0;
 loop { match pc {
 0x110fbaa0 => {
  { let v = 0x11184a80u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184a6cu32; cpu.push(v); }
  { let v: u32 = 0x112c7b20u32; cpu.ecx = v; }
  cpu.push(0x110fbaba); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbad0); }
 let mut pc: u32 = 0x110fbad0;
 loop { match pc {
 0x110fbad0 => {
  { let v: u32 = 0x112c7b20u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbae0); }
 let mut pc: u32 = 0x110fbae0;
 loop { match pc {
 0x110fbae0 => {
  cpu.push(0x110fbae5); f_110fbaf0(cpu);
  pc = 0x110fbb10; continue;
 }
 0x110fbb10 => {
  { let v = 0x110fbb20u32; cpu.push(v); }
  cpu.push(0x110fbb1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbaf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbaf0); }
 let mut pc: u32 = 0x110fbaf0;
 loop { match pc {
 0x110fbaf0 => {
  { let v = 0x11184ac0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184ab0u32; cpu.push(v); }
  { let v: u32 = 0x112c7940u32; cpu.ecx = v; }
  cpu.push(0x110fbb0a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbb20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbb20); }
 let mut pc: u32 = 0x110fbb20;
 loop { match pc {
 0x110fbb20 => {
  { let v: u32 = 0x112c7940u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbb30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbb30); }
 let mut pc: u32 = 0x110fbb30;
 loop { match pc {
 0x110fbb30 => {
  cpu.push(0x110fbb35); f_110fbb40(cpu);
  pc = 0x110fbb60; continue;
 }
 0x110fbb60 => {
  { let v = 0x110fbb70u32; cpu.push(v); }
  cpu.push(0x110fbb6a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbb40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbb40); }
 let mut pc: u32 = 0x110fbb40;
 loop { match pc {
 0x110fbb40 => {
  { let v = 0x11184af8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184aecu32; cpu.push(v); }
  { let v: u32 = 0x112c7700u32; cpu.ecx = v; }
  cpu.push(0x110fbb5a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbb70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbb70); }
 let mut pc: u32 = 0x110fbb70;
 loop { match pc {
 0x110fbb70 => {
  { let v: u32 = 0x112c7700u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbb80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbb80); }
 let mut pc: u32 = 0x110fbb80;
 loop { match pc {
 0x110fbb80 => {
  cpu.push(0x110fbb85); f_110fbb90(cpu);
  pc = 0x110fbbb0; continue;
 }
 0x110fbbb0 => {
  { let v = 0x110fbbc0u32; cpu.push(v); }
  cpu.push(0x110fbbba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbb90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbb90); }
 let mut pc: u32 = 0x110fbb90;
 loop { match pc {
 0x110fbb90 => {
  { let v = 0x11184b2cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184b20u32; cpu.push(v); }
  { let v: u32 = 0x112c7bf0u32; cpu.ecx = v; }
  cpu.push(0x110fbbaa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbbc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbbc0); }
 let mut pc: u32 = 0x110fbbc0;
 loop { match pc {
 0x110fbbc0 => {
  { let v: u32 = 0x112c7bf0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbbd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbbd0); }
 let mut pc: u32 = 0x110fbbd0;
 loop { match pc {
 0x110fbbd0 => {
  cpu.push(0x110fbbd5); f_110fbbe0(cpu);
  pc = 0x110fbc00; continue;
 }
 0x110fbc00 => {
  { let v = 0x110fbc10u32; cpu.push(v); }
  cpu.push(0x110fbc0a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbbe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbbe0); }
 let mut pc: u32 = 0x110fbbe0;
 loop { match pc {
 0x110fbbe0 => {
  { let v = 0x11184b5cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184b50u32; cpu.push(v); }
  { let v: u32 = 0x112c7f10u32; cpu.ecx = v; }
  cpu.push(0x110fbbfa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbc10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbc10); }
 let mut pc: u32 = 0x110fbc10;
 loop { match pc {
 0x110fbc10 => {
  { let v: u32 = 0x112c7f10u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbc20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbc20); }
 let mut pc: u32 = 0x110fbc20;
 loop { match pc {
 0x110fbc20 => {
  cpu.push(0x110fbc25); f_110fbc30(cpu);
  pc = 0x110fbc50; continue;
 }
 0x110fbc50 => {
  { let v = 0x110fbc60u32; cpu.push(v); }
  cpu.push(0x110fbc5a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbc30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbc30); }
 let mut pc: u32 = 0x110fbc30;
 loop { match pc {
 0x110fbc30 => {
  { let v = 0x11184b8cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184b84u32; cpu.push(v); }
  { let v: u32 = 0x112c7ec0u32; cpu.ecx = v; }
  cpu.push(0x110fbc4a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbc60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbc60); }
 let mut pc: u32 = 0x110fbc60;
 loop { match pc {
 0x110fbc60 => {
  { let v: u32 = 0x112c7ec0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbc70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbc70); }
 let mut pc: u32 = 0x110fbc70;
 loop { match pc {
 0x110fbc70 => {
  cpu.push(0x110fbc75); f_110fbc80(cpu);
  pc = 0x110fbcb0; continue;
 }
 0x110fbcb0 => {
  { let v = 0x110fbcc0u32; cpu.push(v); }
  cpu.push(0x110fbcba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbc80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbc80); }
 let mut pc: u32 = 0x110fbc80;
 loop { match pc {
 0x110fbc80 => {
  { let v = 0x11184bc8u32; cpu.push(v); }
  { let v = 0x11184bbcu32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184bb0u32; cpu.push(v); }
  { let v: u32 = 0x112c78f0u32; cpu.ecx = v; }
  cpu.push(0x110fbca0); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbcc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbcc0); }
 let mut pc: u32 = 0x110fbcc0;
 loop { match pc {
 0x110fbcc0 => {
  { let v: u32 = 0x112c78f0u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbcd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbcd0); }
 let mut pc: u32 = 0x110fbcd0;
 loop { match pc {
 0x110fbcd0 => {
  cpu.push(0x110fbcd5); f_110fbce0(cpu);
  pc = 0x110fbd10; continue;
 }
 0x110fbd10 => {
  { let v = 0x110fbd20u32; cpu.push(v); }
  cpu.push(0x110fbd1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbce0); }
 let mut pc: u32 = 0x110fbce0;
 loop { match pc {
 0x110fbce0 => {
  { let v = 0x11184c10u32; cpu.push(v); }
  { let v = 0x11184c00u32; cpu.push(v); }
  { let v = 0x1116b004u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184bf0u32; cpu.push(v); }
  { let v: u32 = 0x112c7c40u32; cpu.ecx = v; }
  cpu.push(0x110fbd00); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbd20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbd20); }
 let mut pc: u32 = 0x110fbd20;
 loop { match pc {
 0x110fbd20 => {
  { let v: u32 = 0x112c7c40u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbd30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbd30); }
 let mut pc: u32 = 0x110fbd30;
 loop { match pc {
 0x110fbd30 => {
  cpu.push(0x110fbd35); f_110fbd40(cpu);
  pc = 0x110fbd60; continue;
 }
 0x110fbd60 => {
  { let v = 0x110fbd70u32; cpu.push(v); }
  cpu.push(0x110fbd6a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbd40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbd40); }
 let mut pc: u32 = 0x110fbd40;
 loop { match pc {
 0x110fbd40 => {
  { let v = 0x11184c34u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184c2cu32; cpu.push(v); }
  { let v: u32 = 0x112c7c90u32; cpu.ecx = v; }
  cpu.push(0x110fbd5a); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbd70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbd70); }
 let mut pc: u32 = 0x110fbd70;
 loop { match pc {
 0x110fbd70 => {
  { let v: u32 = 0x112c7c90u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbd80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbd80); }
 let mut pc: u32 = 0x110fbd80;
 loop { match pc {
 0x110fbd80 => {
  cpu.push(0x110fbd85); f_110fbd90(cpu);
  pc = 0x110fbdb0; continue;
 }
 0x110fbdb0 => {
  { let v = 0x110fbdc0u32; cpu.push(v); }
  cpu.push(0x110fbdba); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbd90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbd90); }
 let mut pc: u32 = 0x110fbd90;
 loop { match pc {
 0x110fbd90 => {
  { let v = 0x11184c74u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184c68u32; cpu.push(v); }
  { let v: u32 = 0x112c76a8u32; cpu.ecx = v; }
  cpu.push(0x110fbdaa); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbdc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbdc0); }
 let mut pc: u32 = 0x110fbdc0;
 loop { match pc {
 0x110fbdc0 => {
  { let v: u32 = 0x112c76a8u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbdd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbdd0); }
 let mut pc: u32 = 0x110fbdd0;
 loop { match pc {
 0x110fbdd0 => {
  cpu.push(0x110fbdd5); f_110fbde0(cpu);
  pc = 0x110fbe10; continue;
 }
 0x110fbe10 => {
  { let v = 0x110fbe20u32; cpu.push(v); }
  cpu.push(0x110fbe1a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbde0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbde0); }
 let mut pc: u32 = 0x110fbde0;
 loop { match pc {
 0x110fbde0 => {
  { let v = 0x11184cc8u32; cpu.push(v); }
  { let v = 0x11184cb0u32; cpu.push(v); }
  { let v = 0x11184cacu32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184c9cu32; cpu.push(v); }
  { let v: u32 = 0x112c7e70u32; cpu.ecx = v; }
  cpu.push(0x110fbe00); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbe20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbe20); }
 let mut pc: u32 = 0x110fbe20;
 loop { match pc {
 0x110fbe20 => {
  { let v: u32 = 0x112c7e70u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbe30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbe30); }
 let mut pc: u32 = 0x110fbe30;
 loop { match pc {
 0x110fbe30 => {
  cpu.push(0x110fbe35); f_110fbe40(cpu);
  pc = 0x110fbe70; continue;
 }
 0x110fbe70 => {
  { let v = 0x110fbe80u32; cpu.push(v); }
  cpu.push(0x110fbe7a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbe40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbe40); }
 let mut pc: u32 = 0x110fbe40;
 loop { match pc {
 0x110fbe40 => {
  { let v = 0x11184d08u32; cpu.push(v); }
  { let v = 0x11184cf4u32; cpu.push(v); }
  { let v = 0x1116c084u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184cecu32; cpu.push(v); }
  { let v: u32 = 0x112c7840u32; cpu.ecx = v; }
  cpu.push(0x110fbe60); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbe80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbe80); }
 let mut pc: u32 = 0x110fbe80;
 loop { match pc {
 0x110fbe80 => {
  { let v: u32 = 0x112c7840u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbe90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbe90); }
 let mut pc: u32 = 0x110fbe90;
 loop { match pc {
 0x110fbe90 => {
  cpu.push(0x110fbe95); f_110fbea0(cpu);
  pc = 0x110fbec0; continue;
 }
 0x110fbec0 => {
  { let v = 0x110fbed0u32; cpu.push(v); }
  cpu.push(0x110fbeca); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbea0); }
 let mut pc: u32 = 0x110fbea0;
 loop { match pc {
 0x110fbea0 => {
  { let v = 0x11184d60u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11184d54u32; cpu.push(v); }
  { let v: u32 = 0x112c7a80u32; cpu.ecx = v; }
  cpu.push(0x110fbeba); f_110a0880(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbed0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbed0); }
 let mut pc: u32 = 0x110fbed0;
 loop { match pc {
 0x110fbed0 => {
  { let v: u32 = 0x112c7a80u32; cpu.ecx = v; }
  f_110a1010(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbee0); }
 let mut pc: u32 = 0x110fbee0;
 loop { match pc {
 0x110fbee0 => {
  cpu.push(0x110fbee5); f_110fbef0(cpu);
  pc = 0x110fbf20; continue;
 }
 0x110fbf20 => {
  { let v = 0x110fbf30u32; cpu.push(v); }
  cpu.push(0x110fbf2a); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbef0); }
 let mut pc: u32 = 0x110fbef0;
 loop { match pc {
 0x110fbef0 => {
  { let v = 0x2ccu32; cpu.push(v); }
  { let v = 0x110fbf50u32; cpu.push(v); }
  { let v = 0x111844f8u32; cpu.push(v); }
  { let v = 0x1116f1e4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1116df30u32; cpu.push(v); }
  { let v: u32 = 0x112c7bc0u32; cpu.ecx = v; }
  cpu.push(0x110fbf15); f_110656a0(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbf30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbf30); }
 let mut pc: u32 = 0x110fbf30;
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
 0x110fbf30 => {
  { let v: u8 = cpu.r8(0x112c76f8u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110fbf4e; continue; }
  pc = 0x110fbf3c; continue;
 }
 0x110fbf3c => {
  { let v: u8 = (cpu.ecx as u8) | (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112c76f8u32, v); }
  { let v: u32 = 0x112c7bc0u32; cpu.ecx = v; }
  pc = 0x11065790; continue;
 }
 0x110fbf4e => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbf50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbf50); }
 let mut pc: u32 = 0x110fbf50;
 loop { match pc {
 0x110fbf50 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fc8bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x2ccu32; cpu.push(v); }
  cpu.push(0x110fbf70); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fbf99; continue; }
  pc = 0x110fbf83; continue;
 }
 0x110fbf83 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110fbf8a); f_110fc040(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110fbf99 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbfb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbfb0); }
 let mut pc: u32 = 0x110fbfb0;
 loop { match pc {
 0x110fbfb0 => {
  { let v: u32 = 0x112c7bc0u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbfc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbfc0); }
 let mut pc: u32 = 0x110fbfc0;
 loop { match pc {
 0x110fbfc0 => {
  cpu.push(0x110fbfc5); f_110fbfd0(cpu);
  pc = 0x110fbff0; continue;
 }
 0x110fbff0 => {
  { let v = 0x110fc000u32; cpu.push(v); }
  cpu.push(0x110fbffa); f_1113988e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fbfd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fbfd0); }
 let mut pc: u32 = 0x110fbfd0;
 loop { match pc {
 0x110fbfd0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x112c78e0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x112c78e4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x112c78e8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fc000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fc000); }
 let mut pc: u32 = 0x110fc000;
 loop { match pc {
 0x110fc000 => {
  { let v: u32 = cpu.r32(0x112c78e0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fc012; continue; }
  pc = 0x110fc009; continue;
 }
 0x110fc009 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fc00f); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110fc012; continue;
 }
 0x110fc012 => {
  { let v: u32 = 0x0u32; cpu.w32(0x112c78e0u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x112c78e4u32, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x112c78e8u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fc040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fc040); }
 let mut pc: u32 = 0x110fc040;
 loop { match pc {
 0x110fc040 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fd24u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fc067); f_1102a360(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1d0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1d4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1d8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1e0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1e4u32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x3u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11156290u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x110fc0b7); f_11006e90(cpu);
  { let v: u32 = 0x224u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x204u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x208u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x20cu32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x210u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x214u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x218u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110fc0f3); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x228u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x22cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x230u32.wrapping_add(cpu.esi), v); }
  { let v = 0x110cbfb0u32; cpu.push(v); }
  { let v = 0x110c1670u32; cpu.push(v); }
  { let v: u32 = 0x234u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x6u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fc12a); f_11139ec9(cpu);
  { let v: u32 = 0x270u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = 0x2a8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x264u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x268u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x26cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x8u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531ecu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x110fc16e); f_11006e90(cpu);
  { let v: u32 = 0x11156a88u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x112c78e0u32); cpu.eax = v; }
  { let v: u8 = 0x9u8; cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x110fc18e; continue; }
  pc = 0x110fc182; continue;
 }
 0x110fc182 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = 0x112c78e0u32; cpu.ecx = v; }
  cpu.push(0x110fc18e); f_11065390(cpu);
  pc = 0x110fc18e; continue;
 }
 0x110fc18e => {
  { let v: u32 = cpu.r32(0x112c78e8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112c78e4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110fc1ab; continue; }
  pc = 0x110fc19d; continue;
 }
 0x110fc19d => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = 0x112c78e0u32; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fc1ab); f_11065390(cpu);
  pc = 0x110fc1ab; continue;
 }
 0x110fc1ab => {
  { let v: u32 = cpu.r32(0x112c78e0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112c78e4u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x112c78e4u32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x112c78e4u32, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x2000000u32; cpu.w32(0x218u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fc218; continue; }
  pc = 0x110fc1dd; continue;
 }
 0x110fc1dd => {
  { cpu.sub32(cpu.r32(0x1d0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if cpu.zf { pc = 0x110fc218; continue; }
  pc = 0x110fc1e5; continue;
 }
 0x110fc1e5 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fc1eb); f_111398cf(cpu);
  { let v: u32 = cpu.r32(0x1d4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x110fc200; continue; }
  pc = 0x110fc1f8; continue;
 }
 0x110fc1f8 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  pc = 0x110fc218; continue;
 }
 0x110fc200 => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fc209); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1d0u32.wrapping_add(cpu.esi), v); }
  pc = 0x110fc218; continue;
 }
 0x110fc218 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110fc220); f_11006e90(cpu);
  { let v: u32 = 0x1116df64u32; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  if cpu.zf { pc = 0x110fc24f; continue; }
  pc = 0x110fc232; continue;
 }
 0x110fc232 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116df74u32; cpu.push(v); }
  { let v = 0x1116df64u32; cpu.push(v); }
  cpu.push(0x110fc24a); f_11139d8d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x110fc257; continue;
 }
 0x110fc24f => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110fc257; continue;
 }
 0x110fc257 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fc25e); f_1100ba10(cpu);
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x220u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1fcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x200u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1f4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1f8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi | 0x200u32; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x234u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x8u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.edx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x4000000u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0x40000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x284u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x160u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x288u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2b8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x41200000u32; cpu.w32(0x2c0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x290u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2c4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2c8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fc330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fc330); }
 let mut pc: u32 = 0x110fc330;
 loop { match pc {
 0x110fc330 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  cpu.push(0x110fc338); f_110fc350(cpu);
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x110fc348; continue; }
  pc = 0x110fc33f; continue;
 }
 0x110fc33f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110fc345); f_11065c10(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110fc348; continue;
 }
 0x110fc348 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fc350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fc350); }
 let mut pc: u32 = 0x110fc350;
 loop { match pc {
 0x110fc350 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fdacu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11156a88u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x112c78e4u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = 0x7u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fc3b2; continue; }
  pc = 0x110fc38b; continue;
 }
 0x110fc38b => {
  { let v: u32 = cpu.r32(0x112c78e0u32); cpu.ecx = v; }
  pc = 0x110fc391; continue;
 }
 0x110fc391 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.esi); }
  if cpu.zf { pc = 0x110fc3ad; continue; }
  pc = 0x110fc395; continue;
 }
 0x110fc395 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x110fc391; continue; }
  pc = 0x110fc39d; continue;
 }
 0x110fc39d => {
  { let v = 0x1116dfbcu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110fc3a8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fc3cd; continue;
 }
 0x110fc3ad => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x110fc3c2; continue; }
  pc = 0x110fc3b2; continue;
 }
 0x110fc3b2 => {
  { let v = 0x1116dfbcu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110fc3bd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fc3cd; continue;
 }
 0x110fc3c2 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x112c78e0u32; cpu.ecx = v; }
  cpu.push(0x110fc3cd); f_11028ff0(cpu);
  pc = 0x110fc3cd; continue;
 }
 0x110fc3cd => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fc3d4); f_110fdfe0(cpu);
  { let v: u32 = cpu.r32(0x2b4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x2a8u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x6u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x110fc3fa; continue; }
  pc = 0x110fc3ef; continue;
 }
 0x110fc3ef => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fc3f7); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x110fc3fa; continue;
 }
 0x110fc3fa => {
  { let v = 0x110cbfb0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = 0x234u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = 0x10u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x5u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fc414); f_11139deb(cpu);
  { let v: u32 = cpu.r32(0x228u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fc42c; continue; }
  pc = 0x110fc423; continue;
 }
 0x110fc423 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fc429); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fc42c; continue;
 }
 0x110fc42c => {
  { let v: u32 = cpu.ebx; cpu.w32(0x228u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x22cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x230u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x224u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u8 = 0x3u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fc470; continue; }
  pc = 0x110fc44d; continue;
 }
 0x110fc44d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110fc46a; continue; }
  pc = 0x110fc456; continue;
 }
 0x110fc456 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110fc46a; continue; }
  pc = 0x110fc45a; continue;
 }
 0x110fc45a => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fc461); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fc467); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fc46a; continue;
 }
 0x110fc46a => {
  { let v: u32 = cpu.ebx; cpu.w32(0x224u32.wrapping_add(cpu.esi), v); }
  pc = 0x110fc470; continue;
 }
 0x110fc470 => {
  { let v: u32 = cpu.r32(0x1f0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1e4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x111531f8u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x110fc496; continue; }
  pc = 0x110fc48b; continue;
 }
 0x110fc48b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fc493); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  pc = 0x110fc496; continue;
 }
 0x110fc496 => {
  { let v: u32 = cpu.r32(0x1d8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fc4ae; continue; }
  pc = 0x110fc4a5; continue;
 }
 0x110fc4a5 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fc4ab); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fc4ae; continue;
 }
 0x110fc4ae => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1d8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1dcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1e0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fc4d7; continue; }
  pc = 0x110fc4ce; continue;
 }
 0x110fc4ce => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fc4d4); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fc4d7; continue;
 }
 0x110fc4d7 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1d0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1d4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x8u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110fc52a; continue; }
  pc = 0x110fc4ff; continue;
 }
 0x110fc4ff => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110fc524; continue; }
  pc = 0x110fc508; continue;
 }
 0x110fc508 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110fc524; continue; }
  pc = 0x110fc50c; continue;
 }
 0x110fc50c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fc51b; continue; }
  pc = 0x110fc512; continue;
 }
 0x110fc512 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fc518); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fc51b; continue;
 }
 0x110fc51b => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fc521); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fc524; continue;
 }
 0x110fc524 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1bcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110fc52a; continue;
 }
 0x110fc52a => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fc539); f_11074d50(cpu);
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
pub fn f_110fc550(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fc550); }
 let mut pc: u32 = 0x110fc550;
 loop { match pc {
 0x110fc550 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x20cu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = 0x208u32.wrapping_add(cpu.esi); cpu.ebp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x204u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x90u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fc580); f_1108b090(cpu);
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v: u32 = 0x210u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x4u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.edi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x8u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v = cpu.rf32(0x21cu32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x111a8218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x21cu32.wrapping_add(cpu.esi), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110fc5f7; continue; }
  pc = 0x110fc5d8; continue;
 }
 0x110fc5d8 => {
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x112c7d80u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fc5ed); f_11012640(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fc5f7 => {
  { let v = 0x112c7d80u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fc603); f_110a2980(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0x7fu8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x90u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fc63d); f_1108b090(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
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
pub fn f_110fc650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fc650); }
 let mut pc: u32 = 0x110fc650;
 loop { match pc {
 0x110fc650 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = 0x112c7d80u32; cpu.push(v); }
  cpu.push(0x110fc661); f_110a2980(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x204u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x208u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x20cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x90u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fc69a); f_1108b090(cpu);
  { let v = cpu.rf32(0x111a8218u32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153200u32); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.st(0) + cpu.rf32(0x48u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v = cpu.rf32(0x111a8218u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x214u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x210u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0x218u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x21cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x80u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1acu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x112c7d80u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fc72e); f_11012640(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fc740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fc740); }
 let mut pc: u32 = 0x110fc740;
 loop { match pc {
 0x110fc740 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v: u32 = 0x270u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x80u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0xcu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fc7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fc7c0); }
 let mut pc: u32 = 0x110fc7c0;
 loop { match pc {
 0x110fc7c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x80u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fc7f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fc7f0); }
 let mut pc: u32 = 0x110fc7f0;
 loop { match pc {
 0x110fc7f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110fc833; continue; }
  pc = 0x110fc805; continue;
 }
 0x110fc805 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fc833; continue; }
  pc = 0x110fc80c; continue;
 }
 0x110fc80c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110fc81f; continue; }
  pc = 0x110fc810; continue;
 }
 0x110fc810 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fc81c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110fc81f; continue;
 }
 0x110fc81f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110fc827); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x154u32.wrapping_add(cpu.edi), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fc833 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110fc83f); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x154u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fc860(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fc860); }
 let mut pc: u32 = 0x110fc860;
 loop { match pc {
 0x110fc860 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fe08u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fc895); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fc8b3); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x11176d24u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fc91c; continue; }
  pc = 0x110fc8ce; continue;
 }
 0x110fc8ce => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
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
  cpu.push(0x110fc8eb); f_11116d20(cpu);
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
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fc939; continue;
 }
 0x110fc91c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fc929); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fc939; continue;
 }
 0x110fc939 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fc951; continue; }
  pc = 0x110fc949; continue;
 }
 0x110fc949 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110fc99b; continue; }
  pc = 0x110fc951; continue;
 }
 0x110fc951 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fc967; continue; }
  pc = 0x110fc95e; continue;
 }
 0x110fc95e => {
  cpu.push(0x110fc963); f_11006d80(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fc967; continue;
 }
 0x110fc967 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fc97d; continue; }
  pc = 0x110fc974; continue;
 }
 0x110fc974 => {
  cpu.push(0x110fc979); f_11006d80(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fc97d; continue;
 }
 0x110fc97d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fcc2b; continue; }
  pc = 0x110fc991; continue;
 }
 0x110fc991 => {
  cpu.push(0x110fc996); f_11006d80(cpu);
  pc = 0x110fcc2b; continue;
 }
 0x110fc99b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110fc9a3); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110fc9aa); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x224u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x110fc9d3; continue; }
  pc = 0x110fc9b6; continue;
 }
 0x110fc9b6 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110fc9c0); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fca88; continue;
 }
 0x110fc9d3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110fc9ef; continue; }
  pc = 0x110fc9da; continue;
 }
 0x110fc9da => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x110fca53; continue;
 }
 0x110fc9ef => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110fca88; continue; }
  pc = 0x110fc9f7; continue;
 }
 0x110fc9f7 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110fc9fe); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110fca40; continue; }
  pc = 0x110fca07; continue;
 }
 0x110fca07 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110fca40; continue; }
  pc = 0x110fca10; continue;
 }
 0x110fca10 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110fca2f; continue; }
  pc = 0x110fca1c; continue;
 }
 0x110fca1c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110fca1c; continue; }
  pc = 0x110fca2d; continue;
 }
 0x110fca2d => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110fca2f; continue;
 }
 0x110fca2f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fca88; continue;
 }
 0x110fca40 => {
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
  pc = 0x110fca53; continue;
 }
 0x110fca53 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110fca5a); f_11116d20(cpu);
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
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110fca88; continue;
 }
 0x110fca88 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fca98); f_1100e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcaaa); f_110021e0(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcab8); f_11001840(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fcac5); f_1108b460(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fcad4); f_11101920(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcae3); f_110021e0(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcaf1); f_11001840(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110fcb42; continue; }
  pc = 0x110fcaf9; continue;
 }
 0x110fcaf9 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.edi); }
  if cpu.zf { pc = 0x110fcb42; continue; }
  pc = 0x110fcafe; continue;
 }
 0x110fcafe => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fcb12); f_1100e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcb24); f_110021e0(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcb32); f_11001840(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fcb3f); f_1108b460(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fcb42; continue;
 }
 0x110fcb42 => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fcb4e); f_11101ca0(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcb5d); f_110021e0(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcb6b); f_11001840(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110fcb84; continue; }
  pc = 0x110fcb73; continue;
 }
 0x110fcb73 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.edi); }
  if cpu.zf { pc = 0x110fcb84; continue; }
  pc = 0x110fcb78; continue;
 }
 0x110fcb78 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fcb81); f_1108b460(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fcb84; continue;
 }
 0x110fcb84 => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fcb90); f_11102080(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x7u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcb9f); f_110021e0(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcbad); f_11001840(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110fcbfe; continue; }
  pc = 0x110fcbb5; continue;
 }
 0x110fcbb5 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.edi); }
  if cpu.zf { pc = 0x110fcbfe; continue; }
  pc = 0x110fcbba; continue;
 }
 0x110fcbba => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fcbce); f_1100e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x8u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcbe0); f_110021e0(cpu);
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcbee); f_11001840(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fcbfb); f_1108b460(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fcbfe; continue;
 }
 0x110fcbfe => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcc0c); f_11001840(cpu);
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcc1a); f_11001840(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcc2b); f_11001840(cpu);
  pc = 0x110fcc2b; continue;
 }
 0x110fcc2b => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fcc40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fcc40); }
 let mut pc: u32 = 0x110fcc40;
 loop { match pc {
 0x110fcc40 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v = cpu.rf32(0x220u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110fce80; continue; }
  pc = 0x110fcc6c; continue;
 }
 0x110fcc6c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fce09; continue; }
  pc = 0x110fcc7b; continue;
 }
 0x110fcc7b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fce09; continue; }
  pc = 0x110fcc86; continue;
 }
 0x110fcc86 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fcc8f); f_11009d00(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x110fccf0; continue; }
  pc = 0x110fcca3; continue;
 }
 0x110fcca3 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  cpu.push(0x110fccbe); f_11116d20(cpu);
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
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110fcd0d; continue;
 }
 0x110fccf0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110fccfb); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110fcd0d; continue;
 }
 0x110fcd0d => {
  cpu.push(0x110fcd12); f_1108c170(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110fce80; continue; }
  pc = 0x110fcd23; continue;
 }
 0x110fcd23 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fcdd8; continue; }
  pc = 0x110fcd2e; continue;
 }
 0x110fcd2e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x110fcdd8; continue; }
  pc = 0x110fcd3a; continue;
 }
 0x110fcd3a => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fcd42); f_11009d00(cpu);
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x110fcda3; continue; }
  pc = 0x110fcd56; continue;
 }
 0x110fcd56 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fcd71); f_11116d20(cpu);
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
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x110fcdc0; continue;
 }
 0x110fcda3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110fcdae); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110fcdc0; continue;
 }
 0x110fcdc0 => {
  cpu.push(0x110fcdc5); f_1108c390(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fce80; continue; }
  pc = 0x110fcdd4; continue;
 }
 0x110fcdd4 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  pc = 0x110fcdd8; continue;
 }
 0x110fcdd8 => {
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fce01; continue; }
  pc = 0x110fcddd; continue;
 }
 0x110fcddd => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11184dc4u32; cpu.push(v); }
  { let v = 0x11184dacu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110fcdf4); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fce01 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x110fce09; continue;
 }
 0x110fce09 => {
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.edi)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x200u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r16(0x2eu32.wrapping_add(cpu.edi)) as i16 as i32 as u32; cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1fcu32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x110fce80; continue; }
  pc = 0x110fce2a; continue;
 }
 0x110fce2a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fce34); f_1112c7f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fce80; continue; }
  pc = 0x110fce38; continue;
 }
 0x110fce38 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fce3f); f_1112c740(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fce80; continue; }
  pc = 0x110fce43; continue;
 }
 0x110fce43 => {
  { let v: u32 = cpu.r32(0x111a8210u32); cpu.edx = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u32 = cpu.edx; cpu.w32(0x220u32.wrapping_add(cpu.ebx), v); }
  if !cpu.zf { pc = 0x110fce6b; continue; }
  pc = 0x110fce53; continue;
 }
 0x110fce53 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1118467cu32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fce61); f_1102bc40(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fce6b => {
  { cpu.sub32(cpu.ebp, 0x1u32); }
  if !cpu.zf { pc = 0x110fce80; continue; }
  pc = 0x110fce70; continue;
 }
 0x110fce70 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11184d9cu32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fce80); f_1102bc40(cpu);
  pc = 0x110fce80; continue;
 }
 0x110fce80 => {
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
pub fn f_110fce90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fce90); }
 let mut pc: u32 = 0x110fce90;
 loop { match pc {
 0x110fce90 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fe30u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcecb); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fcee9); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fd15f; continue; }
  pc = 0x110fcf06; continue;
 }
 0x110fcf06 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fd15f; continue; }
  pc = 0x110fcf11; continue;
 }
 0x110fcf11 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110fcf29; continue; }
  pc = 0x110fcf16; continue;
 }
 0x110fcf16 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110fcf1e); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110fcf25); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110fcf3e; continue;
 }
 0x110fcf29 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110fcf36); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110fcf3e; continue;
 }
 0x110fcf3e => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x110fcf63; continue; }
  pc = 0x110fcf42; continue;
 }
 0x110fcf42 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fcf4e); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fd053; continue;
 }
 0x110fcf63 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110fcfb6; continue; }
  pc = 0x110fcf6b; continue;
 }
 0x110fcf6b => {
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
  cpu.push(0x110fcf87); f_11116d20(cpu);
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
  pc = 0x110fd04d; continue;
 }
 0x110fcfb6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110fd053; continue; }
  pc = 0x110fcfbe; continue;
 }
 0x110fcfbe => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fcfc7); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110fd007; continue; }
  pc = 0x110fcfd1; continue;
 }
 0x110fcfd1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110fd007; continue; }
  pc = 0x110fcfda; continue;
 }
 0x110fcfda => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110fcff8; continue; }
  pc = 0x110fcfe6; continue;
 }
 0x110fcfe6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110fcfe6; continue; }
  pc = 0x110fcff8; continue;
 }
 0x110fcff8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fd051; continue;
 }
 0x110fd007 => {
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
  cpu.push(0x110fd023); f_11116d20(cpu);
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
  pc = 0x110fd04d; continue;
 }
 0x110fd04d => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x110fd051; continue;
 }
 0x110fd051 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110fd053; continue;
 }
 0x110fd053 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x111784f4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd064); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fd072; continue; }
  pc = 0x110fd06b; continue;
 }
 0x110fd06b => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110fd15f; continue;
 }
 0x110fd072 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x111784e0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd083); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fd094; continue; }
  pc = 0x110fd08a; continue;
 }
 0x110fd08a => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x110fd15f; continue;
 }
 0x110fd094 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x111784ccu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd0a5); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fd13d; continue; }
  pc = 0x110fd0b0; continue;
 }
 0x110fd0b0 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fd15f; continue; }
  pc = 0x110fd0c0; continue;
 }
 0x110fd0c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x110fd15f; continue; }
  pc = 0x110fd0cb; continue;
 }
 0x110fd0cb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110fd0d2); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110fd0d9); f_1109d800(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fd0e3); f_110022a0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x11178558u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fd0f4); f_11116800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110fd101; continue; }
  pc = 0x110fd0fb; continue;
 }
 0x110fd0fb => {
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fd15f; continue;
 }
 0x110fd101 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x1117854cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110fd112); f_11116800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110fd123; continue; }
  pc = 0x110fd119; continue;
 }
 0x110fd119 => {
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fd15f; continue;
 }
 0x110fd123 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11184e8cu32; cpu.push(v); }
  { let v = 0x11184e74u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110fd138); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110fd15f; continue;
 }
 0x110fd13d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd149); f_1113a013(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110fd1f3; continue; }
  pc = 0x110fd157; continue;
 }
 0x110fd157 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x110fd1f3; continue; }
  pc = 0x110fd15f; continue;
 }
 0x110fd15f => {
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x200u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x2eu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1fcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110fd19c; continue; }
  pc = 0x110fd180; continue;
 }
 0x110fd180 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fd18e); f_1112c7f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fd1ab; continue; }
  pc = 0x110fd192; continue;
 }
 0x110fd192 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fd19a); f_1112cef0(cpu);
  pc = 0x110fd1ab; continue;
 }
 0x110fd19c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11184e50u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110fd1a8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fd1ab; continue;
 }
 0x110fd1ab => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110fd1c5; continue; }
  pc = 0x110fd1b8; continue;
 }
 0x110fd1b8 => {
  cpu.push(0x110fd1bd); f_11006d80(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fd1c5; continue;
 }
 0x110fd1c5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fd234; continue; }
  pc = 0x110fd1d5; continue;
 }
 0x110fd1d5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fd234; continue; }
  pc = 0x110fd1e6; continue;
 }
 0x110fd1e6 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110fd234; continue; }
  pc = 0x110fd1ea; continue;
 }
 0x110fd1ea => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110fd1f1); f_11007780(cpu);
  pc = 0x110fd234; continue;
 }
 0x110fd1f3 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11184e0cu32; cpu.push(v); }
  { let v = 0x11184e74u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110fd206); f_11065cf0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u8 = 0x0u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fd21f; continue; }
  pc = 0x110fd216; continue;
 }
 0x110fd216 => {
  cpu.push(0x110fd21b); f_11006d80(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fd21f; continue;
 }
 0x110fd21f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fd234; continue; }
  pc = 0x110fd22f; continue;
 }
 0x110fd22f => {
  cpu.push(0x110fd234); f_11006d80(cpu);
  pc = 0x110fd234; continue;
 }
 0x110fd234 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fd250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fd250); }
 let mut pc: u32 = 0x110fd250;
 loop { match pc {
 0x110fd250 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fe48u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fd282); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110fd420; continue; }
  pc = 0x110fd29e; continue;
 }
 0x110fd29e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fd420; continue; }
  pc = 0x110fd2a9; continue;
 }
 0x110fd2a9 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110fd2cf; continue; }
  pc = 0x110fd2ae; continue;
 }
 0x110fd2ae => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110fd2c3; continue; }
  pc = 0x110fd2b3; continue;
 }
 0x110fd2b3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fd2c0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fd2c3; continue;
 }
 0x110fd2c3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110fd2cb); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110fd2e4; continue;
 }
 0x110fd2cf => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110fd2dc); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110fd2e4; continue;
 }
 0x110fd2e4 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110fd309; continue; }
  pc = 0x110fd2e8; continue;
 }
 0x110fd2e8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fd2f4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110fd3a8; continue;
 }
 0x110fd309 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fd362; continue; }
  pc = 0x110fd311; continue;
 }
 0x110fd311 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110fd3a8; continue; }
  pc = 0x110fd319; continue;
 }
 0x110fd319 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fd322); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110fd362; continue; }
  pc = 0x110fd32c; continue;
 }
 0x110fd32c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110fd362; continue; }
  pc = 0x110fd335; continue;
 }
 0x110fd335 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110fd353; continue; }
  pc = 0x110fd341; continue;
 }
 0x110fd341 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110fd341; continue; }
  pc = 0x110fd353; continue;
 }
 0x110fd353 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fd3a8; continue;
 }
 0x110fd362 => {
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
  cpu.push(0x110fd37e); f_11116d20(cpu);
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
  pc = 0x110fd3a8; continue;
 }
 0x110fd3a8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x111784f4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd3b9); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fd3c4; continue; }
  pc = 0x110fd3c0; continue;
 }
 0x110fd3c0 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110fd420; continue;
 }
 0x110fd3c4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x111784e0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd3d5); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fd3e3; continue; }
  pc = 0x110fd3dc; continue;
 }
 0x110fd3dc => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x110fd420; continue;
 }
 0x110fd3e3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x111784ccu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd3f4); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fd402; continue; }
  pc = 0x110fd3fb; continue;
 }
 0x110fd3fb => {
  { let v: u32 = 0x2u32; cpu.esi = v; }
  pc = 0x110fd420; continue;
 }
 0x110fd402 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd40e); f_1113a013(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110fd49c; continue; }
  pc = 0x110fd41c; continue;
 }
 0x110fd41c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110fd49c; continue; }
  pc = 0x110fd420; continue;
 }
 0x110fd420 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110fd438; continue; }
  pc = 0x110fd431; continue;
 }
 0x110fd431 => {
  cpu.push(0x110fd436); f_1112d870(cpu);
  pc = 0x110fd447; continue;
 }
 0x110fd438 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11184e50u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110fd444); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fd447; continue;
 }
 0x110fd447 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fd4e2; continue; }
  pc = 0x110fd45b; continue;
 }
 0x110fd45b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fd4e2; continue; }
  pc = 0x110fd46c; continue;
 }
 0x110fd46c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110fd4e2; continue; }
  pc = 0x110fd470; continue;
 }
 0x110fd470 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fd47f; continue; }
  pc = 0x110fd476; continue;
 }
 0x110fd476 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd47c); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fd47f; continue;
 }
 0x110fd47f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110fd485); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fd49c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11184e0cu32; cpu.push(v); }
  { let v = 0x11184ea4u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110fd4b3); f_11065cf0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fd4e2; continue; }
  pc = 0x110fd4c6; continue;
 }
 0x110fd4c6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fd4e2; continue; }
  pc = 0x110fd4d7; continue;
 }
 0x110fd4d7 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110fd4e2; continue; }
  pc = 0x110fd4db; continue;
 }
 0x110fd4db => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110fd4e2); f_11007780(cpu);
  pc = 0x110fd4e2; continue;
 }
 0x110fd4e2 => {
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
pub fn f_110fd500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fd500); }
 let mut pc: u32 = 0x110fd500;
 loop { match pc {
 0x110fd500 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fe70u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fd53b); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fd559); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.rf32(0x111a8210u32); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x220u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x220u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  if cpu.zf { pc = 0x110fd7dd; continue; }
  pc = 0x110fd58c; continue;
 }
 0x110fd58c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fd7dd; continue; }
  pc = 0x110fd597; continue;
 }
 0x110fd597 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110fd5af; continue; }
  pc = 0x110fd59c; continue;
 }
 0x110fd59c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110fd5a4); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110fd5ab); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110fd5c4; continue;
 }
 0x110fd5af => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110fd5bc); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110fd5c4; continue;
 }
 0x110fd5c4 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x110fd5e9; continue; }
  pc = 0x110fd5c8; continue;
 }
 0x110fd5c8 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fd5d4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fd6d9; continue;
 }
 0x110fd5e9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110fd63c; continue; }
  pc = 0x110fd5f1; continue;
 }
 0x110fd5f1 => {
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
  cpu.push(0x110fd60d); f_11116d20(cpu);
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
  pc = 0x110fd6d3; continue;
 }
 0x110fd63c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110fd6d9; continue; }
  pc = 0x110fd644; continue;
 }
 0x110fd644 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fd64d); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110fd68d; continue; }
  pc = 0x110fd657; continue;
 }
 0x110fd657 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110fd68d; continue; }
  pc = 0x110fd660; continue;
 }
 0x110fd660 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110fd67e; continue; }
  pc = 0x110fd66c; continue;
 }
 0x110fd66c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110fd66c; continue; }
  pc = 0x110fd67e; continue;
 }
 0x110fd67e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fd6d7; continue;
 }
 0x110fd68d => {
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
  cpu.push(0x110fd6a9); f_11116d20(cpu);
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
  pc = 0x110fd6d3; continue;
 }
 0x110fd6d3 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x110fd6d7; continue;
 }
 0x110fd6d7 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110fd6d9; continue;
 }
 0x110fd6d9 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x111784f4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd6ea); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fd6f8; continue; }
  pc = 0x110fd6f1; continue;
 }
 0x110fd6f1 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110fd7dd; continue;
 }
 0x110fd6f8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x111784e0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd709); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fd71a; continue; }
  pc = 0x110fd710; continue;
 }
 0x110fd710 => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x110fd7dd; continue;
 }
 0x110fd71a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x111784ccu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd72b); f_11144cc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fd7c3; continue; }
  pc = 0x110fd736; continue;
 }
 0x110fd736 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fd7dd; continue; }
  pc = 0x110fd746; continue;
 }
 0x110fd746 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x110fd7dd; continue; }
  pc = 0x110fd751; continue;
 }
 0x110fd751 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110fd758); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110fd75f); f_1109d800(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fd769); f_110022a0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x11178558u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fd77a); f_11116800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110fd787; continue; }
  pc = 0x110fd781; continue;
 }
 0x110fd781 => {
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fd7dd; continue;
 }
 0x110fd787 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x1117854cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110fd798); f_11116800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x110fd7a9; continue; }
  pc = 0x110fd79f; continue;
 }
 0x110fd79f => {
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fd7dd; continue;
 }
 0x110fd7a9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11184e8cu32; cpu.push(v); }
  { let v = 0x11184e74u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110fd7be); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110fd7dd; continue;
 }
 0x110fd7c3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd7cf); f_1113a013(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110fd851; continue; }
  pc = 0x110fd7d9; continue;
 }
 0x110fd7d9 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x110fd851; continue; }
  pc = 0x110fd7dd; continue;
 }
 0x110fd7dd => {
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x200u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.r16(0x2eu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1fcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebp.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fd80d; continue; }
  pc = 0x110fd7fe; continue;
 }
 0x110fd7fe => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fd80d); f_1112cea0(cpu);
  pc = 0x110fd80d; continue;
 }
 0x110fd80d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fd823; continue; }
  pc = 0x110fd81a; continue;
 }
 0x110fd81a => {
  cpu.push(0x110fd81f); f_11006d80(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fd823; continue;
 }
 0x110fd823 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x110fd892; continue; }
  pc = 0x110fd833; continue;
 }
 0x110fd833 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.edi); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fd892; continue; }
  pc = 0x110fd844; continue;
 }
 0x110fd844 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fd892; continue; }
  pc = 0x110fd848; continue;
 }
 0x110fd848 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110fd84f); f_11007780(cpu);
  pc = 0x110fd892; continue;
 }
 0x110fd851 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11184e0cu32; cpu.push(v); }
  { let v = 0x11184e74u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x110fd864); f_11065cf0(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u8 = 0x0u8; cpu.w8(0x2cu32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fd87d; continue; }
  pc = 0x110fd874; continue;
 }
 0x110fd874 => {
  cpu.push(0x110fd879); f_11006d80(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fd87d; continue;
 }
 0x110fd87d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x110fd892; continue; }
  pc = 0x110fd88d; continue;
 }
 0x110fd88d => {
  cpu.push(0x110fd892); f_11006d80(cpu);
  pc = 0x110fd892; continue;
 }
 0x110fd892 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fd8b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fd8b0); }
 let mut pc: u32 = 0x110fd8b0;
 loop { match pc {
 0x110fd8b0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fd8d8; continue; }
  pc = 0x110fd8be; continue;
 }
 0x110fd8be => {
  { let v = 0x28u32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.w32(0x1d4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110fd8cf); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  pc = 0x110fd8d8; continue;
 }
 0x110fd8d8 => {
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1d4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110fd997; continue; }
  pc = 0x110fd8ec; continue;
 }
 0x110fd8ec => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110fd925; continue; }
  pc = 0x110fd8f2; continue;
 }
 0x110fd8f2 => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fd905; continue; }
  pc = 0x110fd8fc; continue;
 }
 0x110fd8fc => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd902); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110fd905; continue;
 }
 0x110fd905 => {
  { let v: u32 = 0x0u32; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1d0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1d4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110fd997; continue;
 }
 0x110fd925 => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1d4u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x110fd949; continue; }
  pc = 0x110fd935; continue;
 }
 0x110fd935 => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fd93e); f_11139d50(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  pc = 0x110fd997; continue;
 }
 0x110fd949 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x110fd953; continue; }
  pc = 0x110fd94d; continue;
 }
 0x110fd94d => {
  { let v: u32 = cpu.ecx; cpu.w32(0x1d4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110fd953; continue;
 }
 0x110fd953 => {
  { let v: u32 = cpu.r32(0x1d4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110fd962); f_11139d50(cpu);
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1ccu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fd98e; continue; }
  pc = 0x110fd977; continue;
 }
 0x110fd977 => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110fd977; continue; }
  pc = 0x110fd98e; continue;
 }
 0x110fd98e => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fd994); f_111398cf(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x110fd997; continue;
 }
 0x110fd997 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1d0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fd9c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fd9c0); }
 let mut pc: u32 = 0x110fd9c0;
 loop { match pc {
 0x110fd9c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fda02; continue; }
  pc = 0x110fd9d6; continue;
 }
 0x110fd9d6 => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x110fd9e1; continue;
 }
 0x110fd9e1 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edi); }
  if cpu.zf { pc = 0x110fd9fd; continue; }
  pc = 0x110fd9e5; continue;
 }
 0x110fd9e5 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x110fd9e1; continue; }
  pc = 0x110fd9ed; continue;
 }
 0x110fd9ed => {
  { let v = 0x1116dfbcu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110fd9f8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fda66; continue;
 }
 0x110fd9fd => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fda12; continue; }
  pc = 0x110fda02; continue;
 }
 0x110fda02 => {
  { let v = 0x1116dfbcu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110fda0d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fda66; continue;
 }
 0x110fda12 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x110fda26; continue; }
  pc = 0x110fda16; continue;
 }
 0x110fda16 => {
  { let v = 0x1116e01cu32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110fda21); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fda66; continue;
 }
 0x110fda26 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fda56; continue; }
  pc = 0x110fda2a; continue;
 }
 0x110fda2a => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110fda56; continue; }
  pc = 0x110fda2e; continue;
 }
 0x110fda2e => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1d0u32.wrapping_add(cpu.esi), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fda66; continue; }
  pc = 0x110fda3c; continue;
 }
 0x110fda3c => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x110fda3c; continue; }
  pc = 0x110fda54; continue;
 }
 0x110fda54 => {
  pc = 0x110fda66; continue;
 }
 0x110fda56 => {
  { let v = 0x1116dfecu32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fda63); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fda66; continue;
 }
 0x110fda66 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110fda6d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112cc3a8u32; cpu.push(v); }
  cpu.push(0x110fda78); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fda87; continue; }
  pc = 0x110fda7f; continue;
 }
 0x110fda7f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fda87); f_110fe480(cpu);
  pc = 0x110fda87; continue;
 }
 0x110fda87 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xbcu32.wrapping_add(cpu.edx)); cpu.push(0x110fda92); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fdaa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fdaa0); }
 let mut pc: u32 = 0x110fdaa0;
 loop { match pc {
 0x110fdaa0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110fdb96; continue; }
  pc = 0x110fdac4; continue;
 }
 0x110fdac4 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fdad0; continue; }
  pc = 0x110fdac8; continue;
 }
 0x110fdac8 => {
  { cpu.sub32(cpu.ebp, cpu.r32(0x1d0u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fdae0; continue; }
  pc = 0x110fdad0; continue;
 }
 0x110fdad0 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fdadd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fdae0; continue;
 }
 0x110fdae0 => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(4))); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110fdaf6; continue; }
  pc = 0x110fdaee; continue;
 }
 0x110fdaee => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x110fdb07; continue; }
  pc = 0x110fdaf6; continue;
 }
 0x110fdaf6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fdb04); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fdb07; continue;
 }
 0x110fdb07 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  let t = cpu.r32(0xc0u32.wrapping_add(cpu.edx)); cpu.push(0x110fdb2d); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fdb3c); f_110de790(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fdb85; continue; }
  pc = 0x110fdb4c; continue;
 }
 0x110fdb4c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fdb79; continue; }
  pc = 0x110fdb5d; continue;
 }
 0x110fdb5d => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110fdb79; continue; }
  pc = 0x110fdb61; continue;
 }
 0x110fdb61 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fdb70; continue; }
  pc = 0x110fdb67; continue;
 }
 0x110fdb67 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fdb6d); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fdb70; continue;
 }
 0x110fdb70 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fdb76); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fdb79; continue;
 }
 0x110fdb79 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fdb85; continue;
 }
 0x110fdb85 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x110fdba2; continue; }
  pc = 0x110fdb89; continue;
 }
 0x110fdb89 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fdac4; continue; }
  pc = 0x110fdb96; continue;
 }
 0x110fdb96 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fdba2 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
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
pub fn f_110fdbb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fdbb0); }
 let mut pc: u32 = 0x110fdbb0;
 loop { match pc {
 0x110fdbb0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fe88u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fdbe3); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = 0x7u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11176d24u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fdc01); f_11144d90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fdd41; continue; }
  pc = 0x110fdc0c; continue;
 }
 0x110fdc0c => {
  { let v: u32 = 0x11176d24u32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x110fdc36; continue; }
  pc = 0x110fdc15; continue;
 }
 0x110fdc15 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fdc21); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x110fdd41; continue;
 }
 0x110fdc36 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x110fdc8f; continue; }
  pc = 0x110fdc3e; continue;
 }
 0x110fdc3e => {
  { let v: u32 = 0x11176d24u32; cpu.edi = v; }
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
  cpu.push(0x110fdc5d); f_11116d20(cpu);
  { let v: u32 = 0x11176d24u32; cpu.edi = v; }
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
  pc = 0x110fdd41; continue;
 }
 0x110fdc8f => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x11176d24u32); }
  if cpu.zf { pc = 0x110fdd41; continue; }
  pc = 0x110fdc9b; continue;
 }
 0x110fdc9b => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fdca4); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x11176d24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110fdcf5; continue; }
  pc = 0x110fdcb1; continue;
 }
 0x110fdcb1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x11176d24u32); }
  if cpu.cf { pc = 0x110fdcf5; continue; }
  pc = 0x110fdcbe; continue;
 }
 0x110fdcbe => {
  { let v: u8 = cpu.r8(0x11176d24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x11176d24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110fdce6; continue; }
  pc = 0x110fdcd1; continue;
 }
 0x110fdcd1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x11176d24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110fdcd1; continue; }
  pc = 0x110fdce6; continue;
 }
 0x110fdce6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fdd41; continue;
 }
 0x110fdcf5 => {
  { let v: u32 = 0x11176d24u32; cpu.edi = v; }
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
  cpu.push(0x110fdd14); f_11116d20(cpu);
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
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fdd41; continue;
 }
 0x110fdd41 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fdd4b); f_11001fb0(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.ecx)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x110fdde7; continue; }
  pc = 0x110fdd62; continue;
 }
 0x110fdd62 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fdd72; continue; }
  pc = 0x110fdd66; continue;
 }
 0x110fdd66 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x1d0u32.wrapping_add(cpu.edx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fdd82; continue; }
  pc = 0x110fdd72; continue;
 }
 0x110fdd72 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fdd7f); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fdd82; continue;
 }
 0x110fdd82 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110fdd9c; continue; }
  pc = 0x110fdd94; continue;
 }
 0x110fdd94 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x110fddad; continue; }
  pc = 0x110fdd9c; continue;
 }
 0x110fdd9c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fddaa); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fddad; continue;
 }
 0x110fddad => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110fddd7); f_110de790(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fde3b; continue; }
  pc = 0x110fddde; continue;
 }
 0x110fddde => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fdd62; continue; }
  pc = 0x110fdde7; continue;
 }
 0x110fdde7 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fde24; continue; }
  pc = 0x110fddf7; continue;
 }
 0x110fddf7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fde24; continue; }
  pc = 0x110fde08; continue;
 }
 0x110fde08 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110fde24; continue; }
  pc = 0x110fde0c; continue;
 }
 0x110fde0c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fde1b; continue; }
  pc = 0x110fde12; continue;
 }
 0x110fde12 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fde18); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fde1b; continue;
 }
 0x110fde1b => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110fde21); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fde24; continue;
 }
 0x110fde24 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110fde26; continue;
 }
 0x110fde26 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fde3b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fde78; continue; }
  pc = 0x110fde4b; continue;
 }
 0x110fde4b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fde78; continue; }
  pc = 0x110fde5c; continue;
 }
 0x110fde5c => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110fde78; continue; }
  pc = 0x110fde60; continue;
 }
 0x110fde60 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fde6f; continue; }
  pc = 0x110fde66; continue;
 }
 0x110fde66 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fde6c); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fde6f; continue;
 }
 0x110fde6f => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fde75); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fde78; continue;
 }
 0x110fde78 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x110fde26; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fde80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fde80); }
 let mut pc: u32 = 0x110fde80;
 loop { match pc {
 0x110fde80 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110fdf18; continue; }
  pc = 0x110fde9a; continue;
 }
 0x110fde9a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x110fde9e; continue;
 }
 0x110fde9e => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fdeaa; continue; }
  pc = 0x110fdea2; continue;
 }
 0x110fdea2 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x1d0u32.wrapping_add(cpu.ebx))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fdeba; continue; }
  pc = 0x110fdeaa; continue;
 }
 0x110fdeaa => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fdeb7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fdeba; continue;
 }
 0x110fdeba => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110fded0; continue; }
  pc = 0x110fdec8; continue;
 }
 0x110fdec8 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x110fdee1; continue; }
  pc = 0x110fded0; continue;
 }
 0x110fded0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fdede); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fdee1; continue;
 }
 0x110fdee1 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x278u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110fdf08); f_110de790(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fdf22; continue; }
  pc = 0x110fdf0f; continue;
 }
 0x110fdf0f => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fde9e; continue; }
  pc = 0x110fdf18; continue;
 }
 0x110fdf18 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fdf22 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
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
pub fn f_110fdf30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fdf30); }
 let mut pc: u32 = 0x110fdf30;
 loop { match pc {
 0x110fdf30 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fdf3e); f_110fdaa0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fdf56; continue; }
  pc = 0x110fdf42; continue;
 }
 0x110fdf42 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fdf4a); f_110fdbb0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fdf56; continue; }
  pc = 0x110fdf4e; continue;
 }
 0x110fdf4e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fdf56); f_110fde80(cpu);
  pc = 0x110fdf56; continue;
 }
 0x110fdf56 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fdf60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fdf60); }
 let mut pc: u32 = 0x110fdf60;
 loop { match pc {
 0x110fdf60 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x240u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  pc = 0x110fdf6d; continue;
 }
 0x110fdf6d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110fdf79; continue; }
  pc = 0x110fdf73; continue;
 }
 0x110fdf73 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110fdf79); f_1112cac0(cpu);
  pc = 0x110fdf79; continue;
 }
 0x110fdf79 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x10u32); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x110fdf6d; continue; }
  pc = 0x110fdf82; continue;
 }
 0x110fdf82 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110fdf88); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112b6230u32; cpu.push(v); }
  cpu.push(0x110fdf93); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fdfa1; continue; }
  pc = 0x110fdf9a; continue;
 }
 0x110fdf9a => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110fdfa1); f_110d1c10(cpu);
  pc = 0x110fdfa1; continue;
 }
 0x110fdfa1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fdfb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fdfb0); }
 let mut pc: u32 = 0x110fdfb0;
 loop { match pc {
 0x110fdfb0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x240u32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.edi = v; }
  pc = 0x110fdfbd; continue;
 }
 0x110fdfbd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110fdfc8; continue; }
  pc = 0x110fdfc3; continue;
 }
 0x110fdfc3 => {
  cpu.push(0x110fdfc8); f_1112c9a0(cpu);
  pc = 0x110fdfc8; continue;
 }
 0x110fdfc8 => {
  { let v: u32 = cpu.add32(cpu.esi, 0x10u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.zf { pc = 0x110fdfbd; continue; }
  pc = 0x110fdfce; continue;
 }
 0x110fdfce => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fdfe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fdfe0); }
 let mut pc: u32 = 0x110fdfe0;
 loop { match pc {
 0x110fdfe0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  cpu.push(0x110fdfeb); f_110fdfb0(cpu);
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fe05d; continue; }
  pc = 0x110fdff7; continue;
 }
 0x110fdff7 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x1d0u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fe00f; continue; }
  pc = 0x110fdfff; continue;
 }
 0x110fdfff => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fe00c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fe00f; continue;
 }
 0x110fe00f => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110fe025; continue; }
  pc = 0x110fe01d; continue;
 }
 0x110fe01d => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x110fe036; continue; }
  pc = 0x110fe025; continue;
 }
 0x110fe025 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fe033); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fe036; continue;
 }
 0x110fe036 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110fe058; continue; }
  pc = 0x110fe051; continue;
 }
 0x110fe051 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110fe058); cpu.call(t);
  pc = 0x110fe058; continue;
 }
 0x110fe058 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110fdff7; continue; }
  pc = 0x110fe05d; continue;
 }
 0x110fe05d => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110fe0a2; continue; }
  pc = 0x110fe067; continue;
 }
 0x110fe067 => {
  { cpu.sub32(cpu.r32(0x1d0u32.wrapping_add(cpu.edi)), cpu.ebp); }
  if cpu.zf { pc = 0x110fe0a2; continue; }
  pc = 0x110fe06f; continue;
 }
 0x110fe06f => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fe075); f_111398cf(cpu);
  { let v: u32 = cpu.r32(0x1d4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x110fe08a; continue; }
  pc = 0x110fe082; continue;
 }
 0x110fe082 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x1ccu32.wrapping_add(cpu.edi), v); }
  pc = 0x110fe0a2; continue;
 }
 0x110fe08a => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fe093); f_11139d50(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1ccu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1d0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110fe0a2; continue;
 }
 0x110fe0a2 => {
  { let v: u32 = cpu.r32(0x1dcu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fe0de; continue; }
  pc = 0x110fe0ac; continue;
 }
 0x110fe0ac => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1dcu32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fe0c4; continue; }
  pc = 0x110fe0b4; continue;
 }
 0x110fe0b4 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fe0c1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fe0c4; continue;
 }
 0x110fe0c4 => {
  { let v: u32 = cpu.r32(0x1d8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110fe0d9; continue; }
  pc = 0x110fe0d2; continue;
 }
 0x110fe0d2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.push(0x110fe0d9); cpu.call(t);
  pc = 0x110fe0d9; continue;
 }
 0x110fe0d9 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110fe0ac; continue; }
  pc = 0x110fe0de; continue;
 }
 0x110fe0de => {
  { let v: u32 = cpu.r32(0x1d8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110fe126; continue; }
  pc = 0x110fe0e8; continue;
 }
 0x110fe0e8 => {
  { cpu.sub32(cpu.r32(0x1dcu32.wrapping_add(cpu.edi)), cpu.ebp); }
  if cpu.zf { pc = 0x110fe126; continue; }
  pc = 0x110fe0f0; continue;
 }
 0x110fe0f0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fe0f6); f_111398cf(cpu);
  { let v: u32 = cpu.r32(0x1e0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x110fe10e; continue; }
  pc = 0x110fe103; continue;
 }
 0x110fe103 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x1d8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110fe10e => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fe117); f_11139d50(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1d8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1dcu32.wrapping_add(cpu.edi), v); }
  pc = 0x110fe126; continue;
 }
 0x110fe126 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fe130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fe130); }
 let mut pc: u32 = 0x110fe130;
 loop { match pc {
 0x110fe130 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fe13a); f_110fdf30(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fe150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fe150); }
 let mut pc: u32 = 0x110fe150;
 loop { match pc {
 0x110fe150 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.esi, 0x3u32); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110fe1eb; continue; }
  pc = 0x110fe162; continue;
 }
 0x110fe162 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110fe1eb; continue; }
  pc = 0x110fe16a; continue;
 }
 0x110fe16a => {
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x11156290u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110fe1cb; continue; }
  pc = 0x110fe19b; continue;
 }
 0x110fe19b => {
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x110fe1b0; continue; }
  pc = 0x110fe1a5; continue;
 }
 0x110fe1a5 => {
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x110fe1cb; continue;
 }
 0x110fe1b0 => {
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110fe1cb; continue;
 }
 0x110fe1cb => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110fe1d5); f_11028ce0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fe201; continue; }
  pc = 0x110fe1dc; continue;
 }
 0x110fe1dc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fe1e5); f_110fe530(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x110fe1eb => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11184dc4u32; cpu.push(v); }
  { let v = 0x11184ec0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fe1fe); f_11065cf0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x110fe201; continue;
 }
 0x110fe201 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fe210(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fe210); }
 let mut pc: u32 = 0x110fe210;
 loop { match pc {
 0x110fe210 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114feb8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x24u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.ebp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if !cpu.zf { pc = 0x110fe261; continue; }
  pc = 0x110fe249; continue;
 }
 0x110fe249 => {
  { let v = 0x11184ef4u32; cpu.push(v); }
  { let v = 0x11184ed8u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fe259); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110fe464; continue;
 }
 0x110fe261 => {
  cpu.push(0x110fe266); f_1112cae0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1117ded8u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x3ecu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x110fe27e); f_1102bc40(cpu);
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x110fe444; continue; }
  pc = 0x110fe295; continue;
 }
 0x110fe295 => {
  pc = 0x110fe29b; continue;
 }
 0x110fe297 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x110fe29b; continue;
 }
 0x110fe29b => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fe2a7; continue; }
  pc = 0x110fe29f; continue;
 }
 0x110fe29f => {
  { cpu.sub32(cpu.eax, cpu.r32(0x1d0u32.wrapping_add(cpu.edi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fe2bb; continue; }
  pc = 0x110fe2a7; continue;
 }
 0x110fe2a7 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fe2b4); cpu.call(t);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fe2bb; continue;
 }
 0x110fe2bb => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x110fe2d1; continue; }
  pc = 0x110fe2c9; continue;
 }
 0x110fe2c9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x110fe2e2; continue; }
  pc = 0x110fe2d1; continue;
 }
 0x110fe2d1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fe2df); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fe2e2; continue;
 }
 0x110fe2e2 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110fe300); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112cc3a8u32; cpu.push(v); }
  cpu.push(0x110fe30b); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fe423; continue; }
  pc = 0x110fe316; continue;
 }
 0x110fe316 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x11156290u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fe33f); f_11006e90(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fe34d); f_11070e00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fe423; continue; }
  pc = 0x110fe358; continue;
 }
 0x110fe358 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fe365); f_111059c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fe37d); f_111059c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = 0x2u8; cpu.w8(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fe38d); f_111168a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.w8(0x13u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fe3d5; continue; }
  pc = 0x110fe3a4; continue;
 }
 0x110fe3a4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fe3d1; continue; }
  pc = 0x110fe3b5; continue;
 }
 0x110fe3b5 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110fe3d1; continue; }
  pc = 0x110fe3b9; continue;
 }
 0x110fe3b9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fe3c8; continue; }
  pc = 0x110fe3bf; continue;
 }
 0x110fe3bf => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fe3c5); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fe3c8; continue;
 }
 0x110fe3c8 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110fe3ce); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fe3d1; continue;
 }
 0x110fe3d1 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110fe3d5; continue;
 }
 0x110fe3d5 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fe416; continue; }
  pc = 0x110fe3e5; continue;
 }
 0x110fe3e5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fe412; continue; }
  pc = 0x110fe3f6; continue;
 }
 0x110fe3f6 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110fe412; continue; }
  pc = 0x110fe3fa; continue;
 }
 0x110fe3fa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fe409; continue; }
  pc = 0x110fe400; continue;
 }
 0x110fe400 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fe406); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fe409; continue;
 }
 0x110fe409 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110fe40f); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fe412; continue;
 }
 0x110fe412 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fe416; continue;
 }
 0x110fe416 => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.esp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x110fe423; continue; }
  pc = 0x110fe41c; continue;
 }
 0x110fe41c => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fe423); f_1112c9a0(cpu);
  pc = 0x110fe423; continue;
 }
 0x110fe423 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fe297; continue; }
  pc = 0x110fe440; continue;
 }
 0x110fe440 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x110fe444; continue;
 }
 0x110fe444 => {
  { let v: u32 = cpu.shl32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x240u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = 0x234u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fe464; continue; }
  pc = 0x110fe459; continue;
 }
 0x110fe459 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fe461); f_11006df0(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110fe464; continue;
 }
 0x110fe464 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fe480(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fe480); }
 let mut pc: u32 = 0x110fe480;
 loop { match pc {
 0x110fe480 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x23cu32.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110fe499; continue;
 }
 0x110fe499 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fe4ac); f_11105a90(cpu);
  cpu.push(0x110fe4b1); f_110a35f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fe513; continue; }
  pc = 0x110fe4b8; continue;
 }
 0x110fe4b8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x110fe4c0); f_1112c9a0(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x3ecu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fe513; continue; }
  pc = 0x110fe4d0; continue;
 }
 0x110fe4d0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x110fe4fb; continue; }
  pc = 0x110fe4da; continue;
 }
 0x110fe4da => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ecx)), cpu.edx); }
  if !cpu.zf { pc = 0x110fe4e4; continue; }
  pc = 0x110fe4df; continue;
 }
 0x110fe4df => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x110fe510; continue;
 }
 0x110fe4e4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110fe50b; continue;
 }
 0x110fe4fb => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x110fe50b; continue;
 }
 0x110fe50b => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.esi), v); }
  pc = 0x110fe510; continue;
 }
 0x110fe510 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x110fe513; continue;
 }
 0x110fe513 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esi, 0x10u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110fe499; continue; }
  pc = 0x110fe525; continue;
 }
 0x110fe525 => {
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
pub fn f_110fe530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fe530); }
 let mut pc: u32 = 0x110fe530;
 loop { match pc {
 0x110fe530 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114fef8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x234u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ecx = v; }
  cpu.push(0x110fe568); f_11006e90(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fe57b); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ebx); cpu.eax = v; }
  if cpu.zf { pc = 0x110fe74f; continue; }
  pc = 0x110fe591; continue;
 }
 0x110fe591 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110fe715; continue; }
  pc = 0x110fe598; continue;
 }
 0x110fe598 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110fe6db; continue; }
  pc = 0x110fe59f; continue;
 }
 0x110fe59f => {
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fe5c8; continue; }
  pc = 0x110fe5a8; continue;
 }
 0x110fe5a8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fe5b4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fe78c; continue;
 }
 0x110fe5c8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x110fe621; continue; }
  pc = 0x110fe5d0; continue;
 }
 0x110fe5d0 => {
  { let v: u32 = 0x1118fd24u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fe5ef); f_11116d20(cpu);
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
  pc = 0x110fe78c; continue;
 }
 0x110fe621 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x1118fd24u32); }
  if cpu.zf { pc = 0x110fe78c; continue; }
  pc = 0x110fe62d; continue;
 }
 0x110fe62d => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fe636); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118fd24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110fe68a; continue; }
  pc = 0x110fe643; continue;
 }
 0x110fe643 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1118fd24u32); }
  if cpu.cf { pc = 0x110fe68a; continue; }
  pc = 0x110fe650; continue;
 }
 0x110fe650 => {
  { let v: u8 = cpu.r8(0x1118fd24u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1118fd24u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110fe678; continue; }
  pc = 0x110fe663; continue;
 }
 0x110fe663 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x1118fd24u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110fe663; continue; }
  pc = 0x110fe678; continue;
 }
 0x110fe678 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edx); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fe78c; continue;
 }
 0x110fe68a => {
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
  cpu.push(0x110fe6a9); f_11116d20(cpu);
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
  pc = 0x110fe78c; continue;
 }
 0x110fe6db => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fe6e7); f_11105a50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x110fe700); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fe78c; continue; }
  pc = 0x110fe713; continue;
 }
 0x110fe713 => {
  pc = 0x110fe787; continue;
 }
 0x110fe715 => {
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fe721); f_111059f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x110fe73a); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x110fe78c; continue; }
  pc = 0x110fe74d; continue;
 }
 0x110fe74d => {
  pc = 0x110fe787; continue;
 }
 0x110fe74f => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110fe75b); f_11105a20(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x110fe774); f_11006d80(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fe78c; continue; }
  pc = 0x110fe787; continue;
 }
 0x110fe787 => {
  cpu.push(0x110fe78c); f_11006d80(cpu);
  pc = 0x110fe78c; continue;
 }
 0x110fe78c => {
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x110fe864; continue; }
  pc = 0x110fe79f; continue;
 }
 0x110fe79f => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fe7ab; continue; }
  pc = 0x110fe7a3; continue;
 }
 0x110fe7a3 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x1d0u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fe7bb; continue; }
  pc = 0x110fe7ab; continue;
 }
 0x110fe7ab => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fe7b8); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fe7bb; continue;
 }
 0x110fe7bb => {
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x110fe7d1; continue; }
  pc = 0x110fe7c9; continue;
 }
 0x110fe7c9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x111969d0u32)); }
  if (cpu.sf != cpu.of) { pc = 0x110fe7e2; continue; }
  pc = 0x110fe7d1; continue;
 }
 0x110fe7d1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1116ed18u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fe7df); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110fe7e2; continue;
 }
 0x110fe7e2 => {
  { let v: u32 = cpu.r32(0x11197128u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x268u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110fe800); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112cc3a8u32; cpu.push(v); }
  cpu.push(0x110fe80b); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110fe855; continue; }
  pc = 0x110fe812; continue;
 }
 0x110fe812 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fe81e); f_111059c0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110fe834); f_111168a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x0u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fe84a); f_11001840(cpu);
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x110fe855; continue; }
  pc = 0x110fe84e; continue;
 }
 0x110fe84e => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fe855); f_1112c9a0(cpu);
  pc = 0x110fe855; continue;
 }
 0x110fe855 => {
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110fe79f; continue; }
  pc = 0x110fe864; continue;
 }
 0x110fe864 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fe874); f_1112cac0(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x111709d0u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fe884); f_1102bc40(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fe895); f_11001840(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fe8b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fe8b0); }
 let mut pc: u32 = 0x110fe8b0;
 loop { match pc {
 0x110fe8b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110fe8c9; continue; }
  pc = 0x110fe8b9; continue;
 }
 0x110fe8b9 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110fe8c9; continue; }
  pc = 0x110fe8bd; continue;
 }
 0x110fe8bd => {
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fe8c9 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11184dc4u32; cpu.push(v); }
  { let v = 0x11184f28u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110fe8dc); f_11065cf0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fe8f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fe8f0); }
 let mut pc: u32 = 0x110fe8f0;
 loop { match pc {
 0x110fe8f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x240u32); cpu.ecx = v; }
  pc = 0x110fe8fc; continue;
 }
 0x110fe8fc => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); }
  if cpu.zf { pc = 0x110fe90e; continue; }
  pc = 0x110fe900; continue;
 }
 0x110fe900 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x10u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x110fe8fc; continue; }
  pc = 0x110fe909; continue;
 }
 0x110fe909 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110fe90e => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fe920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fe920); }
 let mut pc: u32 = 0x110fe920;
 loop { match pc {
 0x110fe920 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114ff20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fe956); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110fe993; continue; }
  pc = 0x110fe96d; continue;
 }
 0x110fe96d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x110fe993; continue; }
  pc = 0x110fe974; continue;
 }
 0x110fe974 => {
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x110fe987; continue; }
  pc = 0x110fe978; continue;
 }
 0x110fe978 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110fe984); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110fe987; continue;
 }
 0x110fe987 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fe98f); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110fe9a7; continue;
 }
 0x110fe993 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fe99f); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.esi = v; }
  pc = 0x110fe9a7; continue;
 }
 0x110fe9a7 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x110fe9cb; continue; }
  pc = 0x110fe9ab; continue;
 }
 0x110fe9ab => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fe9b6); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110fea6a; continue;
 }
 0x110fe9cb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110fea24; continue; }
  pc = 0x110fe9d3; continue;
 }
 0x110fe9d3 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x110fea6a; continue; }
  pc = 0x110fe9db; continue;
 }
 0x110fe9db => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fe9e4); f_11116c90(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x110fea24; continue; }
  pc = 0x110fe9ee; continue;
 }
 0x110fe9ee => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110fea24; continue; }
  pc = 0x110fe9f7; continue;
 }
 0x110fe9f7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110fea15; continue; }
  pc = 0x110fea03; continue;
 }
 0x110fea03 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x110fea03; continue; }
  pc = 0x110fea15; continue;
 }
 0x110fea15 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)).wrapping_sub(cpu.edi); cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110fea6a; continue;
 }
 0x110fea24 => {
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
  cpu.push(0x110fea40); f_11116d20(cpu);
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
  pc = 0x110fea6a; continue;
 }
 0x110fea6a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  if cpu.zf { pc = 0x110feac7; continue; }
  pc = 0x110fea7c; continue;
 }
 0x110fea7c => {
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
  cpu.push(0x110fea99); f_11116d20(cpu);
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
  pc = 0x110feae4; continue;
 }
 0x110feac7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fead4); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x110feae4; continue;
 }
 0x110feae4 => {
  { let v: u32 = cpu.r32(0x112cd7bcu32); cpu.ecx = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110feaf9); f_11138f20(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  { let v: u8 = 0x0u8; cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110feb11; continue; }
  pc = 0x110feb08; continue;
 }
 0x110feb08 => {
  cpu.push(0x110feb0d); f_11006d80(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x110feb11; continue;
 }
 0x110feb11 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x110feb84; continue; }
  pc = 0x110feb1d; continue;
 }
 0x110feb1d => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110feb26; continue; }
  pc = 0x110feb21; continue;
 }
 0x110feb21 => {
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110feb36; continue; }
  pc = 0x110feb26; continue;
 }
 0x110feb26 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110feb33); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110feb36; continue;
 }
 0x110feb36 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110feb43); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a7c88u32; cpu.push(v); }
  cpu.push(0x110feb4e); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110feb78; continue; }
  pc = 0x110feb55; continue;
 }
 0x110feb55 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x84u32.wrapping_add(cpu.eax)); cpu.push(0x110feb64); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110feb6b); f_110a2ac0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110feb73); f_110fd8b0(cpu);
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x110feb78; continue;
 }
 0x110feb78 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110feb1d; continue; }
  pc = 0x110feb80; continue;
 }
 0x110feb80 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x110feb9d; continue; }
  pc = 0x110feb84; continue;
 }
 0x110feb84 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11184f44u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110feb9a); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110feb9d; continue;
 }
 0x110feb9d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110febd2; continue; }
  pc = 0x110febad; continue;
 }
 0x110febad => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110febd2; continue; }
  pc = 0x110febbe; continue;
 }
 0x110febbe => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110febd2; continue; }
  pc = 0x110febc2; continue;
 }
 0x110febc2 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110febc9); f_1100a5a0(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110febcf); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110febd2; continue;
 }
 0x110febd2 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110febf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110febf0); }
 let mut pc: u32 = 0x110febf0;
 loop { match pc {
 0x110febf0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114ff7eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fec24); f_110fdf30(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110fec55; continue; }
  pc = 0x110fec2a; continue;
 }
 0x110fec2a => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xdcu32.wrapping_add(cpu.eax)); cpu.push(0x110fec39); cpu.call(t);
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fef24; continue; }
  pc = 0x110fec49; continue;
 }
 0x110fec49 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fec50); f_11006d80(cpu);
  pc = 0x110fef24; continue;
 }
 0x110fec55 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fec5d); f_11065970(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110fed30; continue; }
  pc = 0x110fec6a; continue;
 }
 0x110fec6a => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fec73); f_11087aa0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116ecc0u32; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x68u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fec89); f_11087f10(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fec93); f_110883e0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110fed01; continue; }
  pc = 0x110fec99; continue;
 }
 0x110fec99 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11184fa8u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110feca7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fecb8); f_11028f80(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fecc6); f_11028f80(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fecd4); f_11065c90(cpu);
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fedbf; continue; }
  pc = 0x110fece4; continue;
 }
 0x110fece4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110fedbf; continue; }
  pc = 0x110fecf1; continue;
 }
 0x110fecf1 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fecfa); f_11007780(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110fef26; continue;
 }
 0x110fed01 => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fed14); f_11028f80(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x4u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fed22); f_11028f80(cpu);
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fed30); f_11065c90(cpu);
  pc = 0x110fed30; continue;
 }
 0x110fed30 => {
  let t = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.push(0x110fed33); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110fed6f; continue; }
  pc = 0x110fed39; continue;
 }
 0x110fed39 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11184f80u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110fed47); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110fedbf; continue; }
  pc = 0x110fed56; continue;
 }
 0x110fed56 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110fedbf; continue; }
  pc = 0x110fed5f; continue;
 }
 0x110fed5f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fed68); f_11007780(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110fef26; continue;
 }
 0x110fed6f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110fed75); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x111a7c88u32; cpu.push(v); }
  cpu.push(0x110fed80); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fedc6; continue; }
  pc = 0x110fed87; continue;
 }
 0x110fed87 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11184f80u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110fed95); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x110feda1); cpu.call(t);
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fedbf; continue; }
  pc = 0x110fedad; continue;
 }
 0x110fedad => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110fedbf; continue; }
  pc = 0x110fedb6; continue;
 }
 0x110fedb6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fedbf); f_11007780(cpu);
  pc = 0x110fedbf; continue;
 }
 0x110fedbf => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110fef26; continue;
 }
 0x110fedc6 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110fedd4; continue; }
  pc = 0x110fedca; continue;
 }
 0x110fedca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x110fedd4); cpu.call(t);
  pc = 0x110fedd4; continue;
 }
 0x110fedd4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x84u32.wrapping_add(cpu.eax)); cpu.push(0x110feddf); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110fede6); f_110a2ac0(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xb0u32.wrapping_add(cpu.edx)); cpu.push(0x110fedf5); cpu.call(t);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110fedfd); f_110fd8b0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110fee03); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112cc3a8u32; cpu.push(v); }
  cpu.push(0x110fee0e); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110feeff; continue; }
  pc = 0x110fee19; continue;
 }
 0x110fee19 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110fee20); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = 0x6u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fee40; continue; }
  pc = 0x110fee30; continue;
 }
 0x110fee30 => {
  { let v = 0x112cc5b8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110fee3c); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110fee42; continue;
 }
 0x110fee40 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110fee42; continue;
 }
 0x110fee42 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fee8e; continue; }
  pc = 0x110fee4e; continue;
 }
 0x110fee4e => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110fee55); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  { let v: u8 = 0x7u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fee79; continue; }
  pc = 0x110fee67; continue;
 }
 0x110fee67 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x110fee75); f_11028fc0(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  pc = 0x110fee7b; continue;
 }
 0x110fee79 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110fee7b; continue;
 }
 0x110fee7b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = 0x0u8; cpu.w8(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110fee8a); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  pc = 0x110fee8e; continue;
 }
 0x110fee8e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x38u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fee98); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { let v: u8 = 0x8u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x110feeaf; continue; }
  pc = 0x110feea6; continue;
 }
 0x110feea6 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110feeaf); f_11028600(cpu);
  pc = 0x110feeaf; continue;
 }
 0x110feeaf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x110feec3; continue; }
  pc = 0x110feeb9; continue;
 }
 0x110feeb9 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110feec3); f_11028600(cpu);
  pc = 0x110feec3; continue;
 }
 0x110feec3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ecx = v; }
  cpu.push(0x110feed9); f_11028e20(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x34u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x110feeee); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x111a8218u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110feeff); f_110a26b0(cpu);
  pc = 0x110feeff; continue;
 }
 0x110feeff => {
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fef24; continue; }
  pc = 0x110fef0b; continue;
 }
 0x110fef0b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110fef24; continue; }
  pc = 0x110fef14; continue;
 }
 0x110fef14 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110fef1b); f_1100a5a0(cpu);
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110fef21); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fef24; continue;
 }
 0x110fef24 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x110fef26; continue;
 }
 0x110fef26 => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x54u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110fef40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110fef40); }
 let mut pc: u32 = 0x110fef40;
 loop { match pc {
 0x110fef40 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114ffa3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fef6c); f_110fdf30(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.esi, cpu.ebp); }
  if cpu.zf { pc = 0x110ff02c; continue; }
  pc = 0x110fef78; continue;
 }
 0x110fef78 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0xc0u32.wrapping_add(cpu.eax)); cpu.push(0x110fef87); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11184fe4u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110fef9b); cpu.call(t);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = cpu.edi; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fefde; continue; }
  pc = 0x110fefad; continue;
 }
 0x110fefad => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x110fefda; continue; }
  pc = 0x110fefbe; continue;
 }
 0x110fefbe => {
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if cpu.zf { pc = 0x110fefda; continue; }
  pc = 0x110fefc2; continue;
 }
 0x110fefc2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if cpu.zf { pc = 0x110fefd1; continue; }
  pc = 0x110fefc8; continue;
 }
 0x110fefc8 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110fefce); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fefd1; continue;
 }
 0x110fefd1 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110fefd7); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110fefda; continue;
 }
 0x110fefda => {
  { let v: u32 = cpu.ebp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x110fefde; continue;
 }
 0x110fefde => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110fefe5); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  { let v: u32 = 0x1u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ff017; continue; }
  pc = 0x110feff8; continue;
 }
 0x110feff8 => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110ff004); f_110a01f0(cpu);
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ff012); f_110a26b0(cpu);
  pc = 0x110ff0cd; continue;
 }
 0x110ff017 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ff027); f_110a26b0(cpu);
  pc = 0x110ff0cd; continue;
 }
 0x110ff02c => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x110ff08b; continue; }
  pc = 0x110ff03e; continue;
 }
 0x110ff03e => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110ff059); f_11116d20(cpu);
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
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x110ff0a8; continue;
 }
 0x110ff08b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110ff096); f_11116d20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  pc = 0x110ff0a8; continue;
 }
 0x110ff0a8 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x110ff0af); f_11103810(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110ff0cd; continue; }
  pc = 0x110ff0b5; continue;
 }
 0x110ff0b5 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11184fc0u32; cpu.push(v); }
  let t = cpu.r32(0x111969dcu32); cpu.push(0x110ff0c1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x110ff0cd); f_11029730(cpu);
  pc = 0x110ff0cd; continue;
 }
 0x110ff0cd => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ff0f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ff0f0); }
 let mut pc: u32 = 0x110ff0f0;
 loop { match pc {
 0x110ff0f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  if !cpu.zf { pc = 0x110ff112; continue; }
  pc = 0x110ff0fb; continue;
 }
 0x110ff0fb => {
  { let v = 0x1118501cu32; cpu.push(v); }
  { let v = 0x11185008u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff10b); f_11065cf0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x110ff112 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110ff11a); f_110fdf30(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110ff12b; continue; }
  pc = 0x110ff11e; continue;
 }
 0x110ff11e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110ff12b); f_110fe150(cpu);
  pc = 0x110ff12b; continue;
 }
 0x110ff12b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ff130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ff130); }
 let mut pc: u32 = 0x110ff130;
 loop { match pc {
 0x110ff130 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110ff175; continue; }
  pc = 0x110ff145; continue;
 }
 0x110ff145 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110ff175; continue; }
  pc = 0x110ff14c; continue;
 }
 0x110ff14c => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff15f; continue; }
  pc = 0x110ff150; continue;
 }
 0x110ff150 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff15c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110ff15f; continue;
 }
 0x110ff15f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110ff167); f_1109d800(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x110ff16f); f_110fef40(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x110ff175 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110ff181); f_110a18f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110ff191); f_110fef40(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ff1a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ff1a0); }
 let mut pc: u32 = 0x110ff1a0;
 loop { match pc {
 0x110ff1a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp | 0xffffffffu32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110ff1e4; continue; }
  pc = 0x110ff1b9; continue;
 }
 0x110ff1b9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x110ff1e4; continue; }
  pc = 0x110ff1c1; continue;
 }
 0x110ff1c1 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x110ff1d6; continue; }
  pc = 0x110ff1c6; continue;
 }
 0x110ff1c6 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff1d3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff1d6; continue;
 }
 0x110ff1d6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff1de); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff1fc; continue;
 }
 0x110ff1e4 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff1f1); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff1fc; continue;
 }
 0x110ff1fc => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110ff22f; continue; }
  pc = 0x110ff203; continue;
 }
 0x110ff203 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x110ff22f; continue; }
  pc = 0x110ff20b; continue;
 }
 0x110ff20b => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x110ff220; continue; }
  pc = 0x110ff210; continue;
 }
 0x110ff210 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff21d); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff220; continue;
 }
 0x110ff220 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x110ff22b); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110ff241; continue;
 }
 0x110ff22f => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff23c); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110ff241; continue;
 }
 0x110ff241 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110ff271; continue; }
  pc = 0x110ff248; continue;
 }
 0x110ff248 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x110ff271; continue; }
  pc = 0x110ff250; continue;
 }
 0x110ff250 => {
  { cpu.sub32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff264; continue; }
  pc = 0x110ff254; continue;
 }
 0x110ff254 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff261); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff264; continue;
 }
 0x110ff264 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x110ff26f); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x110ff271; continue;
 }
 0x110ff271 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110ff284); f_11001900(cpu);
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  cpu.push(0x110ff28d); f_11103c30(cpu);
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
pub fn f_110ff2a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ff2a0); }
 let mut pc: u32 = 0x110ff2a0;
 loop { match pc {
 0x110ff2a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110ff2dc; continue; }
  pc = 0x110ff2b1; continue;
 }
 0x110ff2b1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110ff2dc; continue; }
  pc = 0x110ff2bd; continue;
 }
 0x110ff2bd => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff2d0; continue; }
  pc = 0x110ff2c1; continue;
 }
 0x110ff2c1 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff2cd); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff2d0; continue;
 }
 0x110ff2d0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110ff2d8); f_1109d800(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110ff2f1; continue;
 }
 0x110ff2dc => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110ff2e9); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x1118fd24u32; cpu.ebx = v; }
  pc = 0x110ff2f1; continue;
 }
 0x110ff2f1 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110ff34d; continue; }
  pc = 0x110ff2f8; continue;
 }
 0x110ff2f8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110ff34d; continue; }
  pc = 0x110ff300; continue;
 }
 0x110ff300 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x110ff32f; continue; }
  pc = 0x110ff305; continue;
 }
 0x110ff305 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x110ff31a; continue; }
  pc = 0x110ff30a; continue;
 }
 0x110ff30a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff317); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff31a; continue;
 }
 0x110ff31a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x24u32); cpu.ecx = v; }
  cpu.push(0x110ff325); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  pc = 0x110ff353; continue;
 }
 0x110ff32f => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110ff33c); f_110a18f0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  pc = 0x110ff353; continue;
 }
 0x110ff34d => {
  { let v = cpu.rf32(0x11153204u32); cpu.fpush(v); }
  pc = 0x110ff353; continue;
 }
 0x110ff353 => {
  cpu.push(0x110ff358); f_11139dc4(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110ff366); f_11001900(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110ff36d); f_110febf0(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ff380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ff380); }
 let mut pc: u32 = 0x110ff380;
 loop { match pc {
 0x110ff380 => {
  { let v: u32 = cpu.r32(0x111a53f0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x110ff391; continue; }
  pc = 0x110ff38c; continue;
 }
 0x110ff38c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x110ff391 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x5u32); }
  if cpu.zf { pc = 0x110ff3c6; continue; }
  pc = 0x110ff39a; continue;
 }
 0x110ff39a => {
  { cpu.sub32(cpu.edx, 0x6u32); }
  if cpu.zf { pc = 0x110ff3c6; continue; }
  pc = 0x110ff39f; continue;
 }
 0x110ff39f => {
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11156b50u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110ff3b7; continue; }
  pc = 0x110ff3b2; continue;
 }
 0x110ff3b2 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x110ff3b7 => {
  { cpu.sub32(cpu.edx, 0x11u32); }
  if cpu.zf { pc = 0x110ff3c6; continue; }
  pc = 0x110ff3bc; continue;
 }
 0x110ff3bc => {
  { cpu.sub32(cpu.edx, 0x3u32); }
  if cpu.zf { pc = 0x110ff3c6; continue; }
  pc = 0x110ff3c1; continue;
 }
 0x110ff3c1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x110ff3c6 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ff3d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ff3d0); }
 let mut pc: u32 = 0x110ff3d0;
 loop { match pc {
 0x110ff3d0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x1114ffceu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = 0x1ccu32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ff3f9); f_11065bd0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ff414; continue; }
  pc = 0x110ff409; continue;
 }
 0x110ff409 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110ff410); f_1102a360(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110ff416; continue;
 }
 0x110ff414 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110ff416; continue;
 }
 0x110ff416 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(0x110ff428); cpu.call(t);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.push(0x110ff448); cpu.call(t);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x110ff450); f_110768b0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1116b5c4u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xa4u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110ff464); f_1102bc40(cpu);
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110ff46b); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u8 = 0x2u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ff489; continue; }
  pc = 0x110ff47b; continue;
 }
 0x110ff47b => {
  { let v = 0x111a8750u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110ff487); f_110a01f0(cpu);
  pc = 0x110ff48b; continue;
 }
 0x110ff489 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110ff48b; continue;
 }
 0x110ff48b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x3f800000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ff49d); f_110a26b0(cpu);
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ff4ca; continue; }
  pc = 0x110ff4a9; continue;
 }
 0x110ff4a9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  if !cpu.sf { pc = 0x110ff4ca; continue; }
  pc = 0x110ff4b2; continue;
 }
 0x110ff4b2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x110ff4c1; continue; }
  pc = 0x110ff4b8; continue;
 }
 0x110ff4b8 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110ff4be); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110ff4c1; continue;
 }
 0x110ff4c1 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110ff4c7); f_111398cf(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x110ff4ca; continue;
 }
 0x110ff4ca => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110ff4e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110ff4e0); }
 let mut pc: u32 = 0x110ff4e0;
 loop { match pc {
 0x110ff4e0 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111501dbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x9cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = 0x0u32; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110ff575; continue; }
  pc = 0x110ff54d; continue;
 }
 0x110ff54d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110ff575; continue; }
  pc = 0x110ff554; continue;
 }
 0x110ff554 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff567; continue; }
  pc = 0x110ff558; continue;
 }
 0x110ff558 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff564); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff567; continue;
 }
 0x110ff567 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff56f); f_1109db90(cpu);
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110ff58d; continue;
 }
 0x110ff575 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff582); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff58d; continue;
 }
 0x110ff58d => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110ff5c5; continue; }
  pc = 0x110ff599; continue;
 }
 0x110ff599 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110ff5c5; continue; }
  pc = 0x110ff5a0; continue;
 }
 0x110ff5a0 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff5b4; continue; }
  pc = 0x110ff5a4; continue;
 }
 0x110ff5a4 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff5b1); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff5b4; continue;
 }
 0x110ff5b4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x24u32); cpu.ecx = v; }
  cpu.push(0x110ff5bf); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff5d8; continue;
 }
 0x110ff5c5 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff5d1); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff5d8; continue;
 }
 0x110ff5d8 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110ff610; continue; }
  pc = 0x110ff5e4; continue;
 }
 0x110ff5e4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110ff610; continue; }
  pc = 0x110ff5eb; continue;
 }
 0x110ff5eb => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff5ff; continue; }
  pc = 0x110ff5ef; continue;
 }
 0x110ff5ef => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff5fc); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff5ff; continue;
 }
 0x110ff5ff => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x48u32); cpu.ecx = v; }
  cpu.push(0x110ff60a); f_1109df30(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff623; continue;
 }
 0x110ff610 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff61c); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff623; continue;
 }
 0x110ff623 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110ff66c; continue; }
  pc = 0x110ff62f; continue;
 }
 0x110ff62f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110ff66c; continue; }
  pc = 0x110ff636; continue;
 }
 0x110ff636 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff64a; continue; }
  pc = 0x110ff63a; continue;
 }
 0x110ff63a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff647); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff64a; continue;
 }
 0x110ff64a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x6cu32); cpu.ecx = v; }
  cpu.push(0x110ff65a); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x110ff694; continue;
 }
 0x110ff66c => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff678); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff694; continue;
 }
 0x110ff694 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110ff6f8; continue; }
  pc = 0x110ff6b8; continue;
 }
 0x110ff6b8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110ff6f8; continue; }
  pc = 0x110ff6bf; continue;
 }
 0x110ff6bf => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff6d3; continue; }
  pc = 0x110ff6c3; continue;
 }
 0x110ff6c3 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff6d0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff6d3; continue;
 }
 0x110ff6d3 => {
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x90u32); cpu.ecx = v; }
  cpu.push(0x110ff6e6); f_1109dc90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x110ff720; continue;
 }
 0x110ff6f8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff704); f_110a18f0(cpu);
  { let v: u32 = cpu.r32(0x11196960u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11196964u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11196968u32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff720; continue;
 }
 0x110ff720 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x6u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110ff774; continue; }
  pc = 0x110ff744; continue;
 }
 0x110ff744 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110ff774; continue; }
  pc = 0x110ff74b; continue;
 }
 0x110ff74b => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff75f; continue; }
  pc = 0x110ff74f; continue;
 }
 0x110ff74f => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff75c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff75f; continue;
 }
 0x110ff75f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x78u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0xb4u32); cpu.ecx = v; }
  cpu.push(0x110ff772); f_1109dc90(cpu);
  pc = 0x110ff783; continue;
 }
 0x110ff774 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff780); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110ff783; continue;
 }
 0x110ff783 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = 0x7u32; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x110ff7bc; continue; }
  pc = 0x110ff78f; continue;
 }
 0x110ff78f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110ff7bc; continue; }
  pc = 0x110ff796; continue;
 }
 0x110ff796 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff7aa; continue; }
  pc = 0x110ff79a; continue;
 }
 0x110ff79a => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff7a7); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff7aa; continue;
 }
 0x110ff7aa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0xd8u32); cpu.ecx = v; }
  cpu.push(0x110ff7b8); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110ff7ce; continue;
 }
 0x110ff7bc => {
  { let v = 0x7u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff7c9); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110ff7ce; continue;
 }
 0x110ff7ce => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x8u32; cpu.eax = v; }
  if cpu.zf { pc = 0x110ff80d; continue; }
  pc = 0x110ff7de; continue;
 }
 0x110ff7de => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110ff80d; continue; }
  pc = 0x110ff7e5; continue;
 }
 0x110ff7e5 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x110ff7f9; continue; }
  pc = 0x110ff7e9; continue;
 }
 0x110ff7e9 => {
  { let v = 0x1116e104u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  let t = cpu.r32(0x111969e4u32); cpu.push(0x110ff7f6); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110ff7f9; continue;
 }
 0x110ff7f9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(0xfcu32); cpu.ecx = v; }
  cpu.push(0x110ff807); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff825; continue;
 }
 0x110ff80d => {
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff81a); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff825; continue;
 }
 0x110ff825 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110ff845; continue; }
  pc = 0x110ff82c; continue;
 }
 0x110ff82c => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x9u32); }
  if (cpu.sf != cpu.of) { pc = 0x110ff845; continue; }
  pc = 0x110ff832; continue;
 }
 0x110ff832 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x110ff83a); f_110288a0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110ff841); f_1109daa0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110ff857; continue;
 }
 0x110ff845 => {
  { let v = 0x9u32; cpu.push(v); }
  { let v = 0x1116e0ecu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110ff852); f_110a18f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x110ff857; continue;
 }
 0x110ff857 => {
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100f2a; continue; }
  pc = 0x110ff869; continue;
 }
 0x110ff869 => {
  { cpu.sub32(cpu.r32(0xa4u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if cpu.zf { pc = 0x11100f2a; continue; }
  pc = 0x110ff876; continue;
 }
 0x110ff876 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x110ff886); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1118e670u32; cpu.push(v); }
  cpu.push(0x110ff891); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110ff8b8; continue; }
  pc = 0x110ff898; continue;
 }
 0x110ff898 => {
  { cpu.and8(cpu.r8(0x430u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x110ff8b8; continue; }
  pc = 0x110ff8a1; continue;
 }
 0x110ff8a1 => {
  { cpu.sub32(cpu.edi, 0x27u32); }
  if cpu.zf { pc = 0x110ff8b2; continue; }
  pc = 0x110ff8a6; continue;
 }
 0x110ff8a6 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110ff8ae); f_111037b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110ff8b8; continue; }
  pc = 0x110ff8b2; continue;
 }
 0x110ff8b2 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  pc = 0x110ff8b8; continue;
 }
 0x110ff8b8 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110ff8c0); f_111037b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110ffbf1; continue; }
  pc = 0x110ff8c8; continue;
 }
 0x110ff8c8 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110ff8d2; continue; }
  pc = 0x110ff8cc; continue;
 }
 0x110ff8cc => {
  { let v: u32 = cpu.edi; cpu.w32(0x280u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110ff8d2; continue;
 }
 0x110ff8d2 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110ff8d9); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ff8ff; continue; }
  pc = 0x110ff8ef; continue;
 }
 0x110ff8ef => {
  { let v = 0x11194f68u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110ff8fb); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110ff901; continue;
 }
 0x110ff8ff => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110ff901; continue;
 }
 0x110ff901 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x110ff955; continue; }
  pc = 0x110ff912; continue;
 }
 0x110ff912 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110ff919); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x1u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ff942; continue; }
  pc = 0x110ff931; continue;
 }
 0x110ff931 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110ff93e); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110ff944; continue;
 }
 0x110ff942 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110ff944; continue;
 }
 0x110ff944 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110ff955); f_11028600(cpu);
  pc = 0x110ff955; continue;
 }
 0x110ff955 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110ff960); f_11077fa0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ff978); f_110287d0(cpu);
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ff98c); f_11001840(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ff99c); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110ff9e6; continue; }
  pc = 0x110ff9a3; continue;
 }
 0x110ff9a3 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110ff9aa); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x4u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ff9d3; continue; }
  pc = 0x110ff9c2; continue;
 }
 0x110ff9c2 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110ff9cf); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110ff9d5; continue;
 }
 0x110ff9d3 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110ff9d5; continue;
 }
 0x110ff9d5 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110ff9e6); f_11028600(cpu);
  pc = 0x110ff9e6; continue;
 }
 0x110ff9e6 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110ff9f4); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x5u32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffa0c); f_110287d0(cpu);
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x6u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffa20); f_11001840(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffa30); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110ffa7a; continue; }
  pc = 0x110ffa37; continue;
 }
 0x110ffa37 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110ffa3e); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x7u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ffa67; continue; }
  pc = 0x110ffa56; continue;
 }
 0x110ffa56 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110ffa63); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110ffa69; continue;
 }
 0x110ffa67 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110ffa69; continue;
 }
 0x110ffa69 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110ffa7a); f_11028600(cpu);
  pc = 0x110ffa7a; continue;
 }
 0x110ffa7a => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110ffa88); f_11013cd0(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x8u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x110ffaa0); f_110287d0(cpu);
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x9u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffab4); f_11001840(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffac4); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110ffb0e; continue; }
  pc = 0x110ffacb; continue;
 }
 0x110ffacb => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110ffad2); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xau32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ffafb; continue; }
  pc = 0x110ffaea; continue;
 }
 0x110ffaea => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110ffaf7); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110ffafd; continue;
 }
 0x110ffafb => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110ffafd; continue;
 }
 0x110ffafd => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110ffb0e); f_11028600(cpu);
  pc = 0x110ffb0e; continue;
 }
 0x110ffb0e => {
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110ffb1c); f_110497c0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xbu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffb34); f_110287d0(cpu);
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xcu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffb48); f_11001840(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffb58); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110ffba2; continue; }
  pc = 0x110ffb5f; continue;
 }
 0x110ffb5f => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110ffb66); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0xdu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ffb8f; continue; }
  pc = 0x110ffb7e; continue;
 }
 0x110ffb7e => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110ffb8b); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110ffb91; continue;
 }
 0x110ffb8f => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110ffb91; continue;
 }
 0x110ffb91 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110ffba2); f_11028600(cpu);
  pc = 0x110ffba2; continue;
 }
 0x110ffba2 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110ffbb0); f_110497c0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xeu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffbc8); f_110287d0(cpu);
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xfu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffbdc); f_11001840(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffbec); f_11065c90(cpu);
  pc = 0x11100f22; continue;
 }
 0x110ffbf1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x110ffbf8); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1118e670u32; cpu.push(v); }
  cpu.push(0x110ffc03); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110ffd71; continue; }
  pc = 0x110ffc0e; continue;
 }
 0x110ffc0e => {
  { cpu.sub32(cpu.edi, 0x15u32); }
  if cpu.zf { pc = 0x110ffc30; continue; }
  pc = 0x110ffc13; continue;
 }
 0x110ffc13 => {
  { cpu.sub32(cpu.edi, 0x26u32); }
  if cpu.zf { pc = 0x110ffc30; continue; }
  pc = 0x110ffc18; continue;
 }
 0x110ffc18 => {
  { cpu.sub32(cpu.edi, 0x25u32); }
  if cpu.zf { pc = 0x110ffc30; continue; }
  pc = 0x110ffc1d; continue;
 }
 0x110ffc1d => {
  { cpu.sub32(cpu.edi, 0x28u32); }
  if cpu.zf { pc = 0x110ffc30; continue; }
  pc = 0x110ffc22; continue;
 }
 0x110ffc22 => {
  { cpu.sub32(cpu.edi, 0x29u32); }
  if cpu.zf { pc = 0x110ffc30; continue; }
  pc = 0x110ffc27; continue;
 }
 0x110ffc27 => {
  { cpu.sub32(cpu.edi, 0x2cu32); }
  if !cpu.zf { pc = 0x110ffd71; continue; }
  pc = 0x110ffc30; continue;
 }
 0x110ffc30 => {
  { let v = cpu.rf32(0x50u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x88u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x588u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110ffc7d; continue; }
  pc = 0x110ffc47; continue;
 }
 0x110ffc47 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x110ffc67; continue;
 }
 0x110ffc67 => {
  { let v = 0x11185030u32; cpu.push(v); }
  cpu.push(0x110ffc71); f_11001900(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110ffc78); f_110ff3d0(cpu);
  pc = 0x11100f2a; continue;
 }
 0x110ffc7d => {
  { let v = cpu.rf32(0x58cu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x110ffd71; continue; }
  pc = 0x110ffc94; continue;
 }
 0x110ffc94 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110ffcbe; continue; }
  pc = 0x110ffca5; continue;
 }
 0x110ffca5 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x110ffcbe; continue; }
  pc = 0x110ffcb6; continue;
 }
 0x110ffcb6 => {
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  pc = 0x110ffd07; continue;
 }
 0x110ffcbe => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x110ffce1; continue; }
  pc = 0x110ffcdb; continue;
 }
 0x110ffcdb => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  pc = 0x110ffce1; continue;
 }
 0x110ffce1 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x110ffd07; continue;
 }
 0x110ffd07 => {
  { let v = cpu.rf32(0x90u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153300u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110ffd25); f_110dd570(cpu);
  { let v = cpu.rf32(0x58cu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x110ffd4a; continue; }
  pc = 0x110ffd3b; continue;
 }
 0x110ffd3b => {
  { let a = cpu.st(0); let b = cpu.rf32(0x58cu32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x110ffd71; continue; }
  pc = 0x110ffd48; continue;
 }
 0x110ffd48 => {
  pc = 0x110ffd4c; continue;
 }
 0x110ffd4a => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x110ffd4c; continue;
 }
 0x110ffd4c => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x110ffc67; continue;
 }
 0x110ffd71 => {
  { let v: u32 = cpu.r32(0x15cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1110013f; continue; }
  pc = 0x110ffd7f; continue;
 }
 0x110ffd7f => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110ffd8d); f_11101720(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110ffe02; continue; }
  pc = 0x110ffd95; continue;
 }
 0x110ffd95 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110ffdb5); f_11100fe0(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x110ffdbe); f_11101820(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110ffe02; continue; }
  pc = 0x110ffdc2; continue;
 }
 0x110ffdc2 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110ffdc9); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x10u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ffded; continue; }
  pc = 0x110ffddf; continue;
 }
 0x110ffddf => {
  { let v = 0x112c7e70u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110ffdeb); f_110a01f0(cpu);
  pc = 0x110ffdef; continue;
 }
 0x110ffded => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110ffdef; continue;
 }
 0x110ffdef => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffe02); f_110a21f0(cpu);
  pc = 0x110ffe02; continue;
 }
 0x110ffe02 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110ffe10; continue; }
  pc = 0x110ffe0a; continue;
 }
 0x110ffe0a => {
  { let v: u32 = cpu.edi; cpu.w32(0x280u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110ffe10; continue;
 }
 0x110ffe10 => {
  { cpu.sub32(cpu.edi, 0x1fu32); }
  if cpu.zf { pc = 0x110ffe1f; continue; }
  pc = 0x110ffe15; continue;
 }
 0x110ffe15 => {
  { cpu.sub32(cpu.edi, 0x28u32); }
  if cpu.zf { pc = 0x110ffe1f; continue; }
  pc = 0x110ffe1a; continue;
 }
 0x110ffe1a => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if !cpu.zf { pc = 0x110ffe2c; continue; }
  pc = 0x110ffe1f; continue;
 }
 0x110ffe1f => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110ffe2c); f_11104720(cpu);
  pc = 0x110ffe2c; continue;
 }
 0x110ffe2c => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x110ffe33); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x11u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ffe59; continue; }
  pc = 0x110ffe49; continue;
 }
 0x110ffe49 => {
  { let v = 0x11194f68u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x110ffe55); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110ffe5b; continue;
 }
 0x110ffe59 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110ffe5b; continue;
 }
 0x110ffe5b => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110ffeb8; continue; }
  pc = 0x110ffe6d; continue;
 }
 0x110ffe6d => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110ffe74); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x12u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110ffe9d; continue; }
  pc = 0x110ffe8c; continue;
 }
 0x110ffe8c => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110ffe99); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110ffe9f; continue;
 }
 0x110ffe9d => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110ffe9f; continue;
 }
 0x110ffe9f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110ffeb4); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x110ffeb8; continue;
 }
 0x110ffeb8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110ffec2); f_11077fa0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x13u32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffeda); f_110287d0(cpu);
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x14u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110ffeee); f_11001840(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fff02); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110fff54; continue; }
  pc = 0x110fff09; continue;
 }
 0x110fff09 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110fff10); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x15u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fff39; continue; }
  pc = 0x110fff28; continue;
 }
 0x110fff28 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110fff35); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110fff3b; continue;
 }
 0x110fff39 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110fff3b; continue;
 }
 0x110fff3b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110fff50); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x110fff54; continue;
 }
 0x110fff54 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110fff62); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x16u32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fff7a); f_110287d0(cpu);
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x17u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fff8e); f_11001840(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x110fffa2); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110ffff4; continue; }
  pc = 0x110fffa9; continue;
 }
 0x110fffa9 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x110fffb0); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x18u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x110fffd9; continue; }
  pc = 0x110fffc8; continue;
 }
 0x110fffc8 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x110fffd5); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x110fffdb; continue;
 }
 0x110fffd9 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110fffdb; continue;
 }
 0x110fffdb => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x110ffff0); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x110ffff4; continue;
 }
 0x110ffff4 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x110ffffe); f_11013cd0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x19u32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100016); f_110287d0(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1110002a); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11100078; continue; }
  pc = 0x11100031; continue;
 }
 0x11100031 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11100038); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x1au32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11100061; continue; }
  pc = 0x11100050; continue;
 }
 0x11100050 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1110005d); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11100063; continue;
 }
 0x11100061 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11100063; continue;
 }
 0x11100063 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11100078); f_11028600(cpu);
  pc = 0x11100078; continue;
 }
 0x11100078 => {
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11100086); f_110497c0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x1bu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1110009e); f_110287d0(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111000b2); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11100100; continue; }
  pc = 0x111000b9; continue;
 }
 0x111000b9 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x111000c0); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x1cu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111000e9; continue; }
  pc = 0x111000d8; continue;
 }
 0x111000d8 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x111000e5); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x111000eb; continue;
 }
 0x111000e9 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x111000eb; continue;
 }
 0x111000eb => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11100100); f_11028600(cpu);
  pc = 0x11100100; continue;
 }
 0x11100100 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1110010e); f_110497c0(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x1du32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x11100126); f_110287d0(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1110013a); f_11006f10(cpu);
  pc = 0x11100f22; continue;
 }
 0x1110013f => {
  { cpu.and8(cpu.r8(0x160u32.wrapping_add(cpu.ebp)), 0x8u8); }
  if !cpu.zf { pc = 0x11100f2a; continue; }
  pc = 0x1110014c; continue;
 }
 0x1110014c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x11100153); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112b6230u32; cpu.push(v); }
  cpu.push(0x1110015e); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111003b1; continue; }
  pc = 0x11100169; continue;
 }
 0x11100169 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1110017a); f_110fe8b0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x111001c0; continue; }
  pc = 0x11100180; continue;
 }
 0x11100180 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x11100186); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7fb8u32; cpu.push(v); }
  cpu.push(0x11100191); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111001c0; continue; }
  pc = 0x11100198; continue;
 }
 0x11100198 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1110019f); f_110d7790(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111001ad; continue; }
  pc = 0x111001a3; continue;
 }
 0x111001a3 => {
  { let v: u32 = 0x42b40000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x111001c0; continue;
 }
 0x111001ad => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x111001b4); f_110d7780(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111001c0; continue; }
  pc = 0x111001b8; continue;
 }
 0x111001b8 => {
  { let v: u32 = 0x42340000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x111001c0; continue;
 }
 0x111001c0 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0x650u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x650u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11100208; continue; }
  pc = 0x111001ef; continue;
 }
 0x111001ef => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11100208; continue; }
  pc = 0x11100200; continue;
 }
 0x11100200 => {
  { let v = cpu.rf32(0x1115320cu32); cpu.fpush(v); }
  pc = 0x11100251; continue;
 }
 0x11100208 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1110022b; continue; }
  pc = 0x11100225; continue;
 }
 0x11100225 => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  pc = 0x1110022b; continue;
 }
 0x1110022b => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11100251; continue;
 }
 0x11100251 => {
  { let v = cpu.rf32(0x3cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153300u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x11100268); f_110dd570(cpu);
  { let v = cpu.rf32(0x18u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11100306; continue; }
  pc = 0x11100280; continue;
 }
 0x11100280 => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11100306; continue; }
  pc = 0x11100291; continue;
 }
 0x11100291 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11100308; continue; }
  pc = 0x1110029c; continue;
 }
 0x1110029c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x111002a6); f_110d7790(cpu);
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x90u32.wrapping_add(cpu.edx)); cpu.push(0x111002b6); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100308; continue; }
  pc = 0x111002ba; continue;
 }
 0x111002ba => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111002c1); f_11105d40(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x111002c8); f_11105d30(cpu);
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x111002dc); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x111002e7); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111002f9; continue; }
  pc = 0x111002ee; continue;
 }
 0x111002ee => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x111002f9); f_11104690(cpu);
  pc = 0x111002f9; continue;
 }
 0x111002f9 => {
  { let v: u32 = 0x1u32; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  pc = 0x11100308; continue;
 }
 0x11100306 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x11100308; continue;
 }
 0x11100308 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11100318); f_110d5180(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.edi, 0x22u32); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111003b1; continue; }
  pc = 0x11100327; continue;
 }
 0x11100327 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1110032e); f_110d2d80(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1110033b; continue; }
  pc = 0x11100336; continue;
 }
 0x11100336 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x1110033b; continue;
 }
 0x1110033b => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11100348; continue; }
  pc = 0x11100340; continue;
 }
 0x11100340 => {
  { let v: u32 = 0x3u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x11100348; continue;
 }
 0x11100348 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = (cpu.r32(0x28u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11156b58u32); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11100367); f_110d2a60(cpu);
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111532ecu32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1110037e; continue; }
  pc = 0x1110037a; continue;
 }
 0x1110037a => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  pc = 0x1110037e; continue;
 }
 0x1110037e => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x111003ad; continue; }
  pc = 0x1110038b; continue;
 }
 0x1110038b => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.push(0x111003ab); f_110d2a70(cpu);
  pc = 0x111003b1; continue;
 }
 0x111003ad => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x111003b1; continue;
 }
 0x111003b1 => {
  { cpu.and8(cpu.r8(0x34u32.wrapping_add(cpu.esp)), 0x8u8); }
  if !cpu.zf { pc = 0x111005fa; continue; }
  pc = 0x111003bc; continue;
 }
 0x111003bc => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x111005fa; continue; }
  pc = 0x111003c4; continue;
 }
 0x111003c4 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111005fa; continue; }
  pc = 0x111003d2; continue;
 }
 0x111003d2 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x111005fa; continue; }
  pc = 0x111003db; continue;
 }
 0x111003db => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if cpu.zf { pc = 0x111005fa; continue; }
  pc = 0x111003e4; continue;
 }
 0x111003e4 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if cpu.zf { pc = 0x111005fa; continue; }
  pc = 0x111003ed; continue;
 }
 0x111003ed => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if cpu.zf { pc = 0x111005fa; continue; }
  pc = 0x111003f6; continue;
 }
 0x111003f6 => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x32u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf == cpu.of) { pc = 0x1110040f; continue; }
  pc = 0x11100405; continue;
 }
 0x11100405 => {
  { let v: u32 = 0x42480000u32; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x11100417; continue;
 }
 0x1110040f => {
  { let v = (cpu.r32(0x28u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0x28u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11100417; continue;
 }
 0x11100417 => {
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11100420); f_11008400(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11100451; continue; }
  pc = 0x1110042d; continue;
 }
 0x1110042d => {
  { let v = cpu.rf32(0x11153204u32) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x24u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11100451; continue;
 }
 0x11100451 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if cpu.zf { pc = 0x111004ae; continue; }
  pc = 0x1110045a; continue;
 }
 0x1110045a => {
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.esp)), cpu.ebp); }
  if !cpu.zf { pc = 0x111004ae; continue; }
  pc = 0x11100460; continue;
 }
 0x11100460 => {
  { let v: u32 = cpu.r32(0x111a53f8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x111004ae; continue; }
  pc = 0x1110046c; continue;
 }
 0x1110046c => {
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11156b54u32); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x7cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x80u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x80u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x111004ee; continue;
 }
 0x111004ae => {
  { let v = (cpu.r32(0x14u32.wrapping_add(cpu.esp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x111534acu32); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.rf32(0x28u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x7cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x80u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf32(0x38u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x80u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x111004ee; continue;
 }
 0x111004ee => {
  { cpu.and8(cpu.r8(0x34u32.wrapping_add(cpu.esp)), 0x10u8); }
  if cpu.zf { pc = 0x1110050a; continue; }
  pc = 0x111004f5; continue;
 }
 0x111004f5 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x11153dbcu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1110050a; continue; }
  pc = 0x11100502; continue;
 }
 0x11100502 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x11153dbcu32); cpu.fpush(v); }
  pc = 0x1110050a; continue;
 }
 0x1110050a => {
  { let v = cpu.rf32(0x38u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x68u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf32(0x68u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x40u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x6cu32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x6cu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.rf32(0x70u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x70u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  cpu.push(0x1110052d); f_111037b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111005fa; continue; }
  pc = 0x11100535; continue;
 }
 0x11100535 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x1110053c); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x1eu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11100562; continue; }
  pc = 0x11100552; continue;
 }
 0x11100552 => {
  { let v = 0x112c7a30u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x1110055e); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x11100564; continue;
 }
 0x11100562 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11100564; continue;
 }
 0x11100564 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x111005b8; continue; }
  pc = 0x11100575; continue;
 }
 0x11100575 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x1110057c); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = 0x1fu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x111005a5; continue; }
  pc = 0x11100594; continue;
 }
 0x11100594 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x111005a1); f_11028fc0(cpu);
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x111005a7; continue;
 }
 0x111005a5 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x111005a7; continue;
 }
 0x111005a7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x111005b8); f_11028600(cpu);
  pc = 0x111005b8; continue;
 }
 0x111005b8 => {
  { let v = 0x1116df3cu32; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111005c6); f_1109d270(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x20u32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111005de); f_110287d0(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x111005ee); f_11006f10(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x111005f6); f_110a21f0(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x111005fa; continue;
 }
 0x111005fa => {
  { let v: u32 = cpu.r32(0x288u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111007d2; continue; }
  pc = 0x11100608; continue;
 }
 0x11100608 => {
  { cpu.sub32(cpu.edi, 0x27u32); }
  if cpu.zf { pc = 0x111007d2; continue; }
  pc = 0x11100611; continue;
 }
 0x11100611 => {
  { cpu.sub32(cpu.edi, 0xau32); }
  if cpu.zf { pc = 0x111007d2; continue; }
  pc = 0x1110061a; continue;
 }
 0x1110061a => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11100665; continue; }
  pc = 0x1110062b; continue;
 }
 0x1110062b => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x11100665; continue; }
  pc = 0x1110063c; continue;
 }
 0x1110063c => {
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1110065d; continue; }
  pc = 0x11100655; continue;
 }
 0x11100655 => {
  { let v = cpu.rf32(0x11153234u32); cpu.fpush(v); }
  pc = 0x111006c9; continue;
 }
 0x1110065d => {
  { let v = cpu.rf32(0x11153230u32); cpu.fpush(v); }
  pc = 0x111006c9; continue;
 }
 0x11100665 => {
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11100694; continue; }
  pc = 0x11100686; continue;
 }
 0x11100686 => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x11100694; continue;
 }
 0x11100694 => {
  { let v = cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x20u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x24u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x11153228u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b);  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x111006c9; continue; }
  pc = 0x111006c3; continue;
 }
 0x111006c3 => {
  { let v = cpu.st(0) + cpu.rf32(0x11153218u32); cpu.set_st(0, v); }
  pc = 0x111006c9; continue;
 }
 0x111006c9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x111006df); f_11008340(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.rf32(0x90u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) - cpu.rf32(0x7cu32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0) + cpu.rf32(0x11153300u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11100714); f_110dd570(cpu);
  { let a = cpu.st(0); let b = cpu.rf32(0x11153930u32); cpu.fcom(a, b);  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x111007c6; continue; }
  pc = 0x11100728; continue;
 }
 0x11100728 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x1115392cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x111007c8; continue; }
  pc = 0x11100739; continue;
 }
 0x11100739 => {
  { cpu.sub32(cpu.edi, 0x1fu32); }
  if cpu.zf { pc = 0x111007bb; continue; }
  pc = 0x1110073e; continue;
 }
 0x1110073e => {
  { cpu.sub32(cpu.edi, 0x22u32); }
  if cpu.zf { pc = 0x111007bb; continue; }
  pc = 0x11100743; continue;
 }
 0x11100743 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x1110074d); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112c7bc0u32; cpu.push(v); }
  cpu.push(0x11100758); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100768; continue; }
  pc = 0x1110075f; continue;
 }
 0x1110075f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11100768); f_11104690(cpu);
  pc = 0x11100768; continue;
 }
 0x11100768 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1110076f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1118e670u32; cpu.push(v); }
  cpu.push(0x1110077a); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1110078a; continue; }
  pc = 0x11100781; continue;
 }
 0x11100781 => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1110078a); f_11025940(cpu);
  pc = 0x1110078a; continue;
 }
 0x1110078a => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esp; cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v = 0x11185030u32; cpu.push(v); }
  cpu.push(0x111007b4); f_11001900(cpu);
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x111007bb); f_110ff3d0(cpu);
  pc = 0x111007bb; continue;
 }
 0x111007bb => {
  { let v: u32 = cpu.edi; cpu.w32(0x280u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11100f2a; continue;
 }
 0x111007c6 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x111007c8; continue;
 }
 0x111007c8 => {
  { let v: u32 = 0x0u32; cpu.w32(0x288u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111007d2; continue;
 }
 0x111007d2 => {
  { let v: u32 = cpu.r32(0x111a54acu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x111007f6; continue; }
  pc = 0x111007e2; continue;
 }
 0x111007e2 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111007f3); f_1108c5e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x111007f6; continue;
 }
 0x111007f6 => {
  { cpu.sub32(cpu.edi, 0x22u32); }
  if cpu.zf { pc = 0x111008f6; continue; }
  pc = 0x111007ff; continue;
 }
 0x111007ff => {
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { cpu.sub32(cpu.edi, 0x1fu32); }
  { let v = cpu.st(0); cpu.wf32(0x154u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  if cpu.zf { pc = 0x1110081e; continue; }
  pc = 0x11100814; continue;
 }
 0x11100814 => {
  { cpu.sub32(cpu.edi, 0x28u32); }
  if cpu.zf { pc = 0x1110081e; continue; }
  pc = 0x11100819; continue;
 }
 0x11100819 => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if !cpu.zf { pc = 0x11100836; continue; }
  pc = 0x1110081e; continue;
 }
 0x1110081e => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11100836; continue; }
  pc = 0x11100829; continue;
 }
 0x11100829 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11100836); f_11104720(cpu);
  pc = 0x11100836; continue;
 }
 0x11100836 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100844; continue; }
  pc = 0x1110083e; continue;
 }
 0x1110083e => {
  { let v: u32 = cpu.edi; cpu.w32(0x280u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11100844; continue;
 }
 0x11100844 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x1110084e); f_11101720(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100a15; continue; }
  pc = 0x11100856; continue;
 }
 0x11100856 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11100a15; continue; }
  pc = 0x11100865; continue;
 }
 0x11100865 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  cpu.push(0x11100885); f_11100fe0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x1110088c); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1118e670u32; cpu.push(v); }
  cpu.push(0x11100897); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x111008b3; continue; }
  pc = 0x1110089e; continue;
 }
 0x1110089e => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153874u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11100a15; continue; }
  pc = 0x111008b3; continue;
 }
 0x111008b3 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x111008bc); f_11101820(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100a15; continue; }
  pc = 0x111008c4; continue;
 }
 0x111008c4 => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x111008cb); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x21u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11100a00; continue; }
  pc = 0x111008e5; continue;
 }
 0x111008e5 => {
  { let v = 0x112c7e70u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x111008f1); f_110a01f0(cpu);
  pc = 0x11100a02; continue;
 }
 0x111008f6 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x111009e7; continue; }
  pc = 0x11100913; continue;
 }
 0x11100913 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x11100926); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112b6230u32; cpu.push(v); }
  cpu.push(0x11100931); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100943; continue; }
  pc = 0x11100938; continue;
 }
 0x11100938 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  cpu.push(0x11100941); f_110d2a60(cpu);
  pc = 0x1110096a; continue;
 }
 0x11100943 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1110094a); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1118e670u32; cpu.push(v); }
  cpu.push(0x11100955); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100966; continue; }
  pc = 0x1110095c; continue;
 }
 0x1110095c => {
  { let v = cpu.rf32(0x59cu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  pc = 0x1110096a; continue;
 }
 0x11100966 => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x1110096a; continue;
 }
 0x1110096a => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x1110098d; continue; }
  pc = 0x11100977; continue;
 }
 0x11100977 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x34u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x1110099d; continue;
 }
 0x1110098d => {
  { let v = cpu.st(0) - cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x1110099d; continue;
 }
 0x1110099d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x111009a4); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x112b6230u32; cpu.push(v); }
  cpu.push(0x111009af); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111009c4; continue; }
  pc = 0x111009b6; continue;
 }
 0x111009b6 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111009c2); f_110d2a70(cpu);
  pc = 0x111009e7; continue;
 }
 0x111009c4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x111009cb); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1118e670u32; cpu.push(v); }
  cpu.push(0x111009d6); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111009e7; continue; }
  pc = 0x111009dd; continue;
 }
 0x111009dd => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x59cu32.wrapping_add(cpu.edi), v); }
  pc = 0x111009e7; continue;
 }
 0x111009e7 => {
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.rf32(0x34u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf32(0x154u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x11100836; continue;
 }
 0x11100a00 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11100a02; continue;
 }
 0x11100a02 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100a15); f_110a21f0(cpu);
  pc = 0x11100a15; continue;
 }
 0x11100a15 => {
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if cpu.zf { pc = 0x11100a56; continue; }
  pc = 0x11100a28; continue;
 }
 0x11100a28 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x11100a2f); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1118e670u32; cpu.push(v); }
  cpu.push(0x11100a3a); f_11065a20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100a56; continue; }
  pc = 0x11100a41; continue;
 }
 0x11100a41 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11100a48); f_1100c0d0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100a56; continue; }
  pc = 0x11100a4c; continue;
 }
 0x11100a4c => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x154u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11100a56; continue;
 }
 0x11100a56 => {
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153220u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11100d1b; continue; }
  pc = 0x11100a6d; continue;
 }
 0x11100a6d => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf32(0x154u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = 0x50u32; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x154u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11100a8c); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x22u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11100ab2; continue; }
  pc = 0x11100aa2; continue;
 }
 0x11100aa2 => {
  { let v = 0x111954e8u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11100aae); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11100ab4; continue;
 }
 0x11100ab2 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11100ab4; continue;
 }
 0x11100ab4 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11100b11; continue; }
  pc = 0x11100ac6; continue;
 }
 0x11100ac6 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11100acd); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x23u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11100af6; continue; }
  pc = 0x11100ae5; continue;
 }
 0x11100ae5 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11100af2); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11100af8; continue;
 }
 0x11100af6 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11100af8; continue;
 }
 0x11100af8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11100b0d); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x11100b11; continue;
 }
 0x11100b11 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11100b1f); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x24u32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100b37); f_110287d0(cpu);
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x25u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100b4b); f_11001840(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100b5f); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11100bb1; continue; }
  pc = 0x11100b66; continue;
 }
 0x11100b66 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11100b6d); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x26u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11100b96; continue; }
  pc = 0x11100b85; continue;
 }
 0x11100b85 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11100b92); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11100b98; continue;
 }
 0x11100b96 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11100b98; continue;
 }
 0x11100b98 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11100bad); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x11100bb1; continue;
 }
 0x11100bb1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11100bbf); f_11077fa0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x27u32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100bd7); f_110287d0(cpu);
  { let v: u32 = 0x60u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x28u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100beb); f_11001840(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100bff); f_11065c90(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11100c51; continue; }
  pc = 0x11100c06; continue;
 }
 0x11100c06 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11100c0d); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x29u32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11100c36; continue; }
  pc = 0x11100c25; continue;
 }
 0x11100c25 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11100c32); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11100c38; continue;
 }
 0x11100c36 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11100c38; continue;
 }
 0x11100c38 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11100c4d); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x11100c51; continue;
 }
 0x11100c51 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11100c5f); f_1109d4a0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x2au32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100c77); f_110287d0(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100c8b); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11100cdd; continue; }
  pc = 0x11100c92; continue;
 }
 0x11100c92 => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11100c99); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x2bu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11100cc2; continue; }
  pc = 0x11100cb1; continue;
 }
 0x11100cb1 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11100cbe); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11100cc4; continue;
 }
 0x11100cc2 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11100cc4; continue;
 }
 0x11100cc4 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11100cd9); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x11100cdd; continue;
 }
 0x11100cdd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x58u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11100ce7); f_11013cd0(cpu);
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2cu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100cff); f_110287d0(cpu);
  { let v: u32 = 0x54u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100d13); f_11006f10(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11100d1b); f_110a21f0(cpu);
  pc = 0x11100d1b; continue;
 }
 0x11100d1b => {
  { cpu.sub32(cpu.edi, 0x12u32); }
  if cpu.zf { pc = 0x11100d8a; continue; }
  pc = 0x11100d20; continue;
 }
 0x11100d20 => {
  { cpu.sub32(cpu.edi, 0x13u32); }
  if cpu.zf { pc = 0x11100d8a; continue; }
  pc = 0x11100d25; continue;
 }
 0x11100d25 => {
  { cpu.sub32(cpu.edi, 0x7u32); }
  if cpu.zf { pc = 0x11100d8a; continue; }
  pc = 0x11100d2a; continue;
 }
 0x11100d2a => {
  { cpu.sub32(cpu.edi, 0x30u32); }
  if cpu.zf { pc = 0x11100d8a; continue; }
  pc = 0x11100d2f; continue;
 }
 0x11100d2f => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153d88u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11100d56; continue; }
  pc = 0x11100d4e; continue;
 }
 0x11100d4e => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x11100d56; continue;
 }
 0x11100d56 => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x111534f0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11100d80; continue; }
  pc = 0x11100d67; continue;
 }
 0x11100d67 => {
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11100d80; continue; }
  pc = 0x11100d78; continue;
 }
 0x11100d78 => {
  { let v: u32 = 0x3e4ccccdu32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x11100d80; continue;
 }
 0x11100d80 => {
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11100de3; continue;
 }
 0x11100d8a => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x11153d88u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153204u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11100db1; continue; }
  pc = 0x11100da9; continue;
 }
 0x11100da9 => {
  { let v: u32 = 0x3f800000u32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11100db1; continue;
 }
 0x11100db1 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x111534f0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x11100ddb; continue; }
  pc = 0x11100dc2; continue;
 }
 0x11100dc2 => {
  { let v = cpu.rf32(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11100ddb; continue; }
  pc = 0x11100dd3; continue;
 }
 0x11100dd3 => {
  { let v: u32 = 0x3e4ccccdu32; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x11100ddb; continue;
 }
 0x11100ddb => {
  { let v: u32 = 0x0u32; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x11100de3; continue;
 }
 0x11100de3 => {
  { let v = cpu.st(0); cpu.wf32(0x18u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x11153318u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11100dfc; continue; }
  pc = 0x11100df4; continue;
 }
 0x11100df4 => {
  { let v: u32 = 0x40000000u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x11100dfc; continue;
 }
 0x11100dfc => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11100e14); f_110fc650(cpu);
  { let v = cpu.rf32(0x154u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1115320cu32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x41u8); }
  if !cpu.zf { pc = 0x11100f2a; continue; }
  pc = 0x11100e2b; continue;
 }
 0x11100e2b => {
  { let v = 0x50u32; cpu.push(v); }
  cpu.push(0x11100e32); f_1109e800(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x2du32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11100e58; continue; }
  pc = 0x11100e48; continue;
 }
 0x11100e48 => {
  { let v = 0x11194f68u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  cpu.push(0x11100e54); f_110a01f0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11100e5a; continue;
 }
 0x11100e58 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11100e5a; continue;
 }
 0x11100e5a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11100eb7; continue; }
  pc = 0x11100e6c; continue;
 }
 0x11100e6c => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x11100e73); f_11139d50(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = 0x2eu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x11100e9c; continue; }
  pc = 0x11100e8b; continue;
 }
 0x11100e8b => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x11100e98); f_11028fc0(cpu);
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x11100e9e; continue;
 }
 0x11100e9c => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11100e9e; continue;
 }
 0x11100e9e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x11100eb3); f_11028600(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x11100eb7; continue;
 }
 0x11100eb7 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x8cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  cpu.push(0x11100ec4); f_11077fa0(cpu);
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0x2fu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x11100edf); f_110287d0(cpu);
  { let v: u32 = 0x88u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11100ef6); f_11006f10(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11100f02); f_11011540(cpu);
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11100f0a); f_11018cc0(cpu);
  { let v: u32 = 0x48u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11100f16); f_110daa90(cpu);
  { let v: u32 = 0x1cu32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x11100f22); f_110daa90(cpu);
  pc = 0x11100f22; continue;
 }
 0x11100f22 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  cpu.push(0x11100f2a); f_110a21f0(cpu);
  pc = 0x11100f2a; continue;
 }
 0x11100f2a => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xa8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11100f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11100f50); }
 let mut pc: u32 = 0x11100f50;
 loop { match pc {
 0x11100f50 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x30u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11100f6b; continue; }
  pc = 0x11100f5c; continue;
 }
 0x11100f5c => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x11100fa0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = cpu.r32(0x11100f98u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11100f6b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11100f7b; continue; }
  pc = 0x11100f73; continue;
 }
 0x11100f73 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x11100f7b => {
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.zf { pc = 0x11100f92; continue; }
  pc = 0x11100f80; continue;
 }
 0x11100f80 => {
  { cpu.sub32(cpu.ecx, 0x12u32); }
  if cpu.zf { pc = 0x11100f92; continue; }
  pc = 0x11100f85; continue;
 }
 0x11100f85 => {
  { cpu.sub32(cpu.ecx, 0x1fu32); }
  if cpu.zf { pc = 0x11100f92; continue; }
  pc = 0x11100f8a; continue;
 }
 0x11100f8a => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x11100f92 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11100f98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11100f98); }
 let mut pc: u32 = 0x11100f98;
 loop { match pc {
 0x11100f98 => {
  { let a = cpu.edx; let b = cpu.eax; { let v: u32 = b; cpu.edx = v; } { let v: u32 = a; cpu.eax = v; } }
  cpu.unimplemented(0x11100f99, "Movups");
  { let v: u32 = cpu.imul2_32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x10u32); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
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
  {  }
  {  }
  {  }
  {  }
  f_11100fe0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11100fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11100fa0); }
 let mut pc: u32 = 0x11100fa0;
 loop { match pc {
 0x11100fa0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x90909090u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); cpu.w8(0x90909090u32.wrapping_add(cpu.eax), v); }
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
  f_11100fe0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
