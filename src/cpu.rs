use std::num::Wrapping;

use rand::{Rng, rngs::ThreadRng};

pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 32;

#[allow(unused)]
pub struct CHIP8 {
    registers: [Wrapping<u8>; 0xF + 1],
    memory: [u8; 0xFFF + 1],
    index: u16,
    pc: u16,
    stack: [u16; 0xF + 1],
    sp: u8,
    delay_timer: u8,
    sound_timer: u8,
    pub keypad: [u8; 0xF + 1],
    pub video: [u32; WIDTH * HEIGHT],
    opcode: u16,
    fontset: [u8; FONTSET_SIZE as usize],
    rng: ThreadRng,
    table: [fn(&mut Self); 0xF + 1],
    table0: [fn(&mut Self); 0xF + 1],
    table8: [fn(&mut Self); 0xF + 1],
    table_e: [fn(&mut Self); 0xF + 1],
    table_f: [fn(&mut Self); 0xFF + 1],
}

#[allow(unused)]
pub trait Chip8Opcodes {
    fn op_table0(&mut self) {}
    fn op_table8(&mut self) {}
    fn op_table_e(&mut self) {}
    fn op_table_f(&mut self) {}
    /// 0000 - NOP
    fn op_nop(&mut self) {}
    /// 00E0 - CLS
    /// Clear the display.
    fn op_00e0(&mut self) {}
    /// 00EE - RET
    fn op_00ee(&mut self) {}
    /// 0nnn - SYS addr
    fn op_0nnn(&mut self) {}
    /// 1nnn - JP addr
    fn op_1nnn(&mut self) {}
    /// 2nnn - CALL addr
    fn op_2nnn(&mut self) {}
    /// 3xkk - SE Vx, byte
    fn op_3xkk(&mut self) {}
    /// 4xkk - SNE Vx, byte
    fn op_4xkk(&mut self) {}
    /// 5xy0 - SE Vx, Vy
    fn op_5xy0(&mut self) {}
    /// 6xkk - LD Vx, byte
    fn op_6xkk(&mut self) {}
    /// 7xkk - ADD Vx, byte
    fn op_7xkk(&mut self) {}
    /// 8xy0 - LD Vx, Vy
    fn op_8xy0(&mut self) {}
    /// 8xy1 - OR Vx, Vy
    fn op_8xy1(&mut self) {}
    /// 8xy2 - AND Vx, Vy
    fn op_8xy2(&mut self) {}
    /// 8xy3 - XOR Vx, Vy
    fn op_8xy3(&mut self) {}
    /// 8xy4 - ADD Vx, Vy
    fn op_8xy4(&mut self) {}
    /// 8xy5 - SUB Vx, Vy
    fn op_8xy5(&mut self) {}
    /// 8xy6 - SHR Vx {, Vy}
    fn op_8xy6(&mut self) {}
    /// 8xy7 - SUBN Vx, Vy
    fn op_8xy7(&mut self) {}
    /// 8xyE - SHL Vx {, Vy}
    fn op_8xye(&mut self) {}
    /// 9xy0 - SNE Vx, Vy
    fn op_9xy0(&mut self) {}
    /// Annn - LD I, addr
    fn op_annn(&mut self) {}
    /// Bnnn - JP V0, addr
    fn op_bnnn(&mut self) {}
    /// Cxkk - RND Vx, byte
    fn op_cxkk(&mut self) {}
    /// Dxyn - DRW Vx, Vy, nibble
    fn op_dxyn(&mut self) {}
    /// Ex9E - SKP Vx
    fn op_ex9e(&mut self) {}
    /// ExA1 - SKNP Vx
    fn op_exa1(&mut self) {}
    /// Fx07 - LD Vx, DT
    fn op_fx07(&mut self) {}
    /// Fx0A - LD Vx, K
    fn op_fx0a(&mut self) {}
    /// Fx15 - LD DT, Vx
    fn op_fx15(&mut self) {}
    /// Fx18 - LD ST, Vx
    fn op_fx18(&mut self) {}
    /// Fx1E - ADD I, Vx
    fn op_fx1e(&mut self) {}
    /// Fx29 - LD F, Vx
    fn op_fx29(&mut self) {}
    /// Fx33 - LD B, Vx
    fn op_fx33(&mut self) {}
    /// Fx55 - LD [I], Vx
    fn op_fx55(&mut self) {}
    /// Fx65 - LD Vx, [I]
    fn op_fx65(&mut self) {}
}

const FONTSET_SIZE: u8 = 80;
const START_ADDRESS: u16 = 0x200;
const FONTSET_START_ADDRESS: u16 = 0x200;

#[allow(unused)]
impl CHIP8 {
    pub fn new() -> Self {
        Self {
            registers: [Wrapping::<u8>(0x0); 0xF + 1],
            memory: [0x0; 0xFFF + 1],
            index: 0x0,
            pc: 0x0,
            stack: [0x0; 0xF + 1],
            sp: 0x0,
            delay_timer: 0x0,
            sound_timer: 0x0,
            keypad: [0x0; 0xF + 1],
            video: [0x0; WIDTH * HEIGHT],
            opcode: 0x0,
            fontset: [
                0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
                0x20, 0x60, 0x20, 0x20, 0x70, // 1
                0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
                0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
                0x90, 0x90, 0xF0, 0x10, 0x10, // 4
                0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
                0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
                0xF0, 0x10, 0x20, 0x40, 0x40, // 7
                0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
                0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
                0xF0, 0x90, 0xF0, 0x90, 0x90, // A
                0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
                0xF0, 0x80, 0x80, 0x80, 0xF0, // C
                0xE0, 0x90, 0x90, 0x90, 0xE0, // D
                0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
                0xF0, 0x80, 0xF0, 0x80, 0x80, // F
            ],
            rng: rand::rng(),
            table: [Chip8Opcodes::op_nop; 0xF + 1],
            table0: [Chip8Opcodes::op_nop; 0xF + 1],
            table8: [Chip8Opcodes::op_nop; 0xF + 1],
            table_e: [Chip8Opcodes::op_nop; 0xF + 1],
            table_f: [Chip8Opcodes::op_nop; 0xFF + 1],
        }
    }

    pub fn init(&mut self) {
        self.pc = START_ADDRESS;

        for (i, b) in self.fontset.iter().enumerate() {
            self.memory[FONTSET_START_ADDRESS as usize + i] = *b;
        }

        // self.index = FONTSET_START_ADDRESS;
        // self.opcode = 0x0005;
        // self.op_dxyn();
        // assert_eq!(self.video[0x0], u32::MAX);

        // self.table[0x0](self); #Executing
        self.table[0x0] = Chip8Opcodes::op_table0;
        self.table[0x1] = Chip8Opcodes::op_1nnn;
        self.table[0x2] = Chip8Opcodes::op_2nnn;
        self.table[0x3] = Chip8Opcodes::op_3xkk;
        self.table[0x4] = Chip8Opcodes::op_4xkk;
        self.table[0x5] = Chip8Opcodes::op_5xy0;
        self.table[0x6] = Chip8Opcodes::op_6xkk;
        self.table[0x7] = Chip8Opcodes::op_7xkk;
        self.table[0x8] = Chip8Opcodes::op_table8;
        self.table[0x9] = Chip8Opcodes::op_9xy0;
        self.table[0xA] = Chip8Opcodes::op_annn;
        self.table[0xB] = Chip8Opcodes::op_bnnn;
        self.table[0xC] = Chip8Opcodes::op_cxkk;
        self.table[0xD] = Chip8Opcodes::op_dxyn;
        self.table[0xE] = Chip8Opcodes::op_table_e;
        self.table[0xF] = Chip8Opcodes::op_table_f;

        self.table0[0x0] = Chip8Opcodes::op_00e0;
        self.table0[0xE] = Chip8Opcodes::op_00ee;

        self.table8[0x0] = Chip8Opcodes::op_8xy0;
        self.table8[0x1] = Chip8Opcodes::op_8xy1;
        self.table8[0x2] = Chip8Opcodes::op_8xy2;
        self.table8[0x3] = Chip8Opcodes::op_8xy3;
        self.table8[0x4] = Chip8Opcodes::op_8xy4;
        self.table8[0x5] = Chip8Opcodes::op_8xy5;
        self.table8[0x6] = Chip8Opcodes::op_8xy6;
        self.table8[0x7] = Chip8Opcodes::op_8xy7;
        self.table8[0xe] = Chip8Opcodes::op_8xye;

        self.table_e[0x1] = Chip8Opcodes::op_exa1;
        self.table_e[0xe] = Chip8Opcodes::op_ex9e;

        self.table_f[0x07] = Chip8Opcodes::op_fx07;
        self.table_f[0x0A] = Chip8Opcodes::op_fx0a;
        self.table_f[0x15] = Chip8Opcodes::op_fx15;
        self.table_f[0x18] = Chip8Opcodes::op_fx18;
        self.table_f[0x1E] = Chip8Opcodes::op_fx1e;
        self.table_f[0x29] = Chip8Opcodes::op_fx29;
        self.table_f[0x33] = Chip8Opcodes::op_fx33;
        self.table_f[0x55] = Chip8Opcodes::op_fx55;
        self.table_f[0x65] = Chip8Opcodes::op_fx65;
    }

    pub fn load(&mut self, rom: &Vec<u8>) {
        for (i, b) in rom.iter().enumerate() {
            self.memory[START_ADDRESS as usize + i] = *b;
        }
    }

    pub fn cycle(&mut self) {
        // FETCH
        self.opcode = ((self.memory[self.pc as usize] as u16) << 8)
            | self.memory[(self.pc + 1) as usize] as u16;

        // let op = self.opcode;
        // println!("{op:x}");
        // INCREMENT POINTER
        self.pc += 2;

        // DECODE & EXECUTE
        let addr = (self.opcode & 0xF000) >> 12;
        self.table[addr as usize](self);

        // Decrement the delay if has been set
        if (self.delay_timer > 0) {
            self.delay_timer -= 1;
        }

        // Decrement the sound delay if has been set
        if (self.sound_timer > 0) {
            self.sound_timer -= 1;
        }
    }
}

impl Chip8Opcodes for CHIP8 {
    fn op_nop(&mut self) {}

    // ! SecondaryTables
    fn op_table0(&mut self) {
        let postaddr = self.opcode & 0x000F;
        self.table0[postaddr as usize](self);
    }

    fn op_table8(&mut self) {
        let postaddr = self.opcode & 0x000F;
        self.table8[postaddr as usize](self);
    }

    fn op_table_e(&mut self) {
        let postaddr = self.opcode & 0x000F;
        self.table_e[postaddr as usize](self);
    }

    fn op_table_f(&mut self) {
        let postaddr = self.opcode & 0x00FF;
        self.table_f[postaddr as usize](self);
    }

    fn op_00e0(&mut self) {
        self.video.fill(0);
        // println!("CLS");
    }

    fn op_00ee(&mut self) {
        self.sp -= 1;
        self.pc = self.stack[self.sp as usize];
        // println!("RET");
    }

    fn op_0nnn(&mut self) {}

    fn op_1nnn(&mut self) {
        let address = self.opcode & 0x0FFF;
        self.pc = address;
        // println!("JP");
    }

    fn op_2nnn(&mut self) {
        let address = self.opcode & 0x0FFF;
        self.stack[self.sp as usize] = self.pc;
        self.sp += 1;
        self.pc = address;
        // println!("CALL");
    }

    fn op_3xkk(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let byte = (self.opcode & 0x00FF) as u8;

        if self.registers[vx as usize].0 == byte {
            self.pc += 2;
        }
        // println!("SE");
    }

    fn op_4xkk(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let byte = (self.opcode & 0x00FF) as u8;

        if self.registers[vx as usize].0 != byte {
            self.pc += 2;
        }
        // println!("SNE");
    }

    fn op_5xy0(&mut self) {
        if (self.opcode & 0x000F) != 0 {
            return;
        }

        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let vy = ((self.opcode & 0x00F0) >> 4) as u8;

        if self.registers[vx as usize] == self.registers[vy as usize] {
            self.pc += 2;
        }
        // println!("SE");
    }

    fn op_6xkk(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let byte = (self.opcode & 0x00FF) as u8;

        self.registers[vx as usize].0 = byte;
        // println!("LD");
    }

    fn op_7xkk(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let byte = (self.opcode & 0x00FF) as u8;

        self.registers[vx as usize] += byte;
        // println!("ADD");
    }

    fn op_8xy0(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let vy = ((self.opcode & 0x00F0) >> 4) as u8;

        self.registers[vx as usize] = self.registers[vy as usize];
        // println!("LD");
    }

    fn op_8xy1(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let vy = ((self.opcode & 0x00F0) >> 4) as u8;

        self.registers[vx as usize] |= self.registers[vy as usize];
        // println!("OR");
    }

    fn op_8xy2(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let vy = ((self.opcode & 0x00F0) >> 4) as u8;

        self.registers[vx as usize] &= self.registers[vy as usize];
        // println!("AND");
    }

    fn op_8xy3(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let vy = ((self.opcode & 0x00F0) >> 4) as u8;

        self.registers[vx as usize] ^= self.registers[vy as usize];
        // println!("XOR");
    }

    fn op_8xy4(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let vy = ((self.opcode & 0x00F0) >> 4) as u8;

        let sum: u16 = self.registers[vx as usize].0 as u16 + self.registers[vy as usize].0 as u16;

        if sum > 255u16 {
            self.registers[0xF].0 = 1;
        } else {
            self.registers[0xF].0 = 0;
        }

        self.registers[vx as usize].0 = (sum & 0xFF) as u8;
        // println!("ADD");
    }

    fn op_8xy5(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let vy = ((self.opcode & 0x00F0) >> 4) as u8;

        if self.registers[vx as usize] > self.registers[vy as usize] {
            self.registers[0xF].0 = 1;
        } else {
            self.registers[0xF].0 = 0;
        }

        self.registers[vx as usize] -= self.registers[vy as usize];
        // println!("SUB");
    }

    fn op_8xy6(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;

        // LSB in VF
        self.registers[0xF].0 = self.registers[vx as usize].0 & 0x1;

        self.registers[vx as usize] >>= 1;
        // println!("SHR");
    }

    fn op_8xy7(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let vy = ((self.opcode & 0x00F0) >> 4) as u8;

        if self.registers[vy as usize] > self.registers[vx as usize] {
            self.registers[0xF].0 = 1;
        } else {
            self.registers[0xF].0 = 0;
        }

        self.registers[vx as usize] = self.registers[vy as usize] - self.registers[vx as usize];
        // println!("SUBN");
    }

    fn op_8xye(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;

        // MSB in VF
        self.registers[0xF].0 = (self.registers[vx as usize].0 & 0x80) >> 7;

        self.registers[vx as usize] <<= 1;
        // println!("SHL");
    }

    fn op_9xy0(&mut self) {
        if (self.opcode & 0x000F) != 0 {
            return;
        }

        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let vy = ((self.opcode & 0x00F0) >> 4) as u8;

        if self.registers[vx as usize].0 != self.registers[vy as usize].0 {
            self.pc += 2;
        }
        // println!("SNE");
    }

    fn op_annn(&mut self) {
        let address = self.opcode & 0x0FFF;

        self.index = address;
        // println!("LD");
    }

    fn op_bnnn(&mut self) {
        let address = self.opcode & 0x0FFF;

        self.pc = self.registers[0x0].0 as u16 + address;
        // println!("JP");
    }

    fn op_cxkk(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let byte = (self.opcode & 0x00FF) as u8;

        self.registers[vx as usize].0 = self.rng.random_range(0..=u8::MAX) as u8 & byte;

        // println!("RND");
    }

    fn op_dxyn(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let vy = ((self.opcode & 0x00F0) >> 4) as u8;
        let height = (self.opcode & 0x000F) as u8;

        let x_pos = Wrapping::<u8>(self.registers[vx as usize].0 % WIDTH as u8);
        let y_pos = Wrapping::<u8>(self.registers[vy as usize].0 % HEIGHT as u8);

        self.registers[0xF].0 = 0;

        for row in 0..height {
            let sprite_byte = self.memory[(self.index + row as u16) as usize];

            for col in 0..8 {
                let sprite_pixel = sprite_byte & (0x80 >> col);
                let y = (y_pos + Wrapping::<u8>(row)).0 as usize;
                let x = (x_pos + Wrapping::<u8>(col)).0 as usize;
                let screen_pixel_pos = (y * WIDTH + x) % 2048;
                let screen_pixel = self.video[screen_pixel_pos];

                if sprite_pixel != 0x0 {
                    if screen_pixel == u32::MAX {
                        self.registers[0xF].0 = 1;
                    }
                    self.video[screen_pixel_pos] ^= u32::MAX;
                }
            }
        }
        // println!("DRW");
    }

    fn op_ex9e(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let key = self.registers[vx as usize];

        if self.keypad[key.0 as usize] != 0x0 {
            self.pc += 2;
        }

        // println!("SKP");
    }

    fn op_exa1(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let key = self.registers[vx as usize];

        if self.keypad[key.0 as usize] == 0x0 {
            self.pc += 2;
        }
        // println!("SKNP");
    }

    fn op_fx07(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;

        self.registers[vx as usize].0 = self.delay_timer;
        // println!("LD");
    }

    fn op_fx0a(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;

        let mut i = 0usize;
        loop {
            if self.keypad[i] != 0x0 {
                self.registers[vx as usize].0 = i as u8;
                break;
            }
            i += 1;
            if i >= 16 {
                self.pc -= 2;
                break;
            }
        }

        // println!("LD");
    }

    fn op_fx15(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        self.delay_timer = self.registers[vx as usize].0;
        // println!("LD");
    }

    fn op_fx18(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        self.sound_timer = self.registers[vx as usize].0;
        // println!("LD");
    }

    fn op_fx1e(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;

        self.index += self.registers[vx as usize].0 as u16;

        // println!("ADD");
    }

    fn op_fx29(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;

        let digit = self.registers[vx as usize].0;

        self.index = FONTSET_START_ADDRESS + (5 * digit as u16);
    }

    fn op_fx33(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;
        let mut value = self.registers[vx as usize].0;

        // Unidades
        self.memory[(self.index + 2) as usize] = value % 10;
        value /= 10;

        // Dezenas
        self.memory[(self.index + 1) as usize] = value % 10;
        value /= 10;

        // Centenas
        self.memory[(self.index) as usize] = value % 10;

        // println!("LD");
    }

    fn op_fx55(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;

        for i in 0..=vx {
            self.memory[(self.index + i as u16) as usize] = self.registers[i as usize].0;
        }

        // println!("LD");
    }

    fn op_fx65(&mut self) {
        let vx = ((self.opcode & 0x0F00) >> 8) as u8;

        for i in 0..=vx {
            self.registers[i as usize].0 = self.memory[(self.index + i as u16) as usize];
        }

        // println!("LD");
    }
}

#[cfg(test)]
mod cpu_tests {
    use super::*;

    #[test]
    fn test_init() {
        let mut cpu = CHIP8::new();
        cpu.init();
        assert_eq!(cpu.pc, 0x200);
        assert_eq!(
            cpu.fontset,
            &cpu.memory[FONTSET_START_ADDRESS as usize
                ..(FONTSET_START_ADDRESS + FONTSET_SIZE as u16) as usize]
        );
    }

    #[test]
    fn test_load() {
        let rom: Vec<u8> = [0xFF; 2048].to_vec();

        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.load(&rom);

        assert_eq!(
            &rom,
            &cpu.memory[(START_ADDRESS as usize)..(START_ADDRESS as usize) + rom.len()]
        )
    }

    #[test]
    fn test_op_00e0() {
        let mut cpu = CHIP8::new();
        let zeroes = [0u32; 2048];

        cpu.video.fill(1);
        assert_ne!(&cpu.video, &zeroes);
        cpu.op_00e0();
        assert_eq!(&cpu.video, &zeroes);
    }

    #[test]
    fn test_op_00ee() {
        let mut cpu = CHIP8::new();

        // CALL OP
        cpu.stack[cpu.sp as usize] = 0x200;
        cpu.sp += 1;
        cpu.pc = 0x400;

        // RET
        cpu.op_00ee();
        assert_eq!(cpu.sp, 0);
        assert_eq!(cpu.pc, 0x200);
    }

    #[test]
    fn test_op_1nnn() {
        let mut cpu = CHIP8::new();

        cpu.opcode = 0x9225;

        cpu.op_1nnn();

        assert_eq!(cpu.pc, 0x225);
    }

    #[test]
    fn test_op_2nnn() {
        let mut cpu = CHIP8::new();

        cpu.pc = 0x200;
        cpu.opcode = 0x9225;

        cpu.op_2nnn();

        assert_eq!(cpu.sp, 1);
        assert_eq!(cpu.stack[(cpu.sp - 1) as usize], 0x200);
        assert_eq!(cpu.pc, 0x225);
    }

    #[test]
    fn test_op_3xkk() {
        let mut cpu = CHIP8::new();

        cpu.pc = 0x200;
        cpu.opcode = 0x9725;
        cpu.registers[0x7].0 = 0x25;

        cpu.op_3xkk();

        assert_eq!(cpu.pc, 0x202);
    }

    #[test]
    fn test_op_4xkk() {
        let mut cpu = CHIP8::new();

        cpu.pc = 0x200;
        cpu.opcode = 0x9725;
        cpu.registers[0x7].0 = 0x25;

        cpu.op_4xkk();

        assert_eq!(cpu.pc, 0x200);

        cpu.registers[0x7].0 = 0x24;

        cpu.op_4xkk();

        assert_eq!(cpu.pc, 0x202);
    }

    #[test]
    fn test_op_5xy0() {
        let mut cpu = CHIP8::new();

        cpu.pc = 0x200;
        cpu.opcode = 0xB7A0;
        cpu.registers[0x7].0 = 0x24;
        cpu.registers[0xA].0 = 0x25;

        cpu.op_5xy0();

        assert_eq!(cpu.pc, 0x200);

        cpu.registers[0xA].0 = 0x24;

        cpu.op_5xy0();

        assert_eq!(cpu.pc, 0x202);
    }

    #[test]
    fn test_op_6xkk() {
        let mut cpu = CHIP8::new();

        cpu.opcode = 0x0001;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0x0].0, 0x1);
        cpu.opcode = 0x0102;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0x1].0, 0x2);
        cpu.opcode = 0x0203;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0x2].0, 0x3);
        cpu.opcode = 0x0304;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0x3].0, 0x4);
        cpu.opcode = 0x0405;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0x4].0, 0x5);
        cpu.opcode = 0x0506;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0x5].0, 0x6);
        cpu.opcode = 0x0607;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0x6].0, 0x7);
        cpu.opcode = 0x0708;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0x7].0, 0x8);
        cpu.opcode = 0x0809;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0x8].0, 0x9);
        cpu.opcode = 0x090A;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0x9].0, 0xA);
        cpu.opcode = 0x0A0B;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0xA].0, 0xB);
        cpu.opcode = 0x0B0C;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0xB].0, 0xC);
        cpu.opcode = 0x0C0D;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0xC].0, 0xD);
        cpu.opcode = 0x0D0E;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0xD].0, 0xE);
        cpu.opcode = 0x0E0F;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0xE].0, 0xF);
        cpu.opcode = 0x0F10;
        cpu.op_6xkk();
        assert_eq!(cpu.registers[0xF].0, 0x10);
    }

    #[test]
    fn test_op_7xkk() {
        let mut cpu = CHIP8::new();

        cpu.opcode = 0x0FFF;
        cpu.op_7xkk();
        assert_eq!(cpu.registers[0xF].0, 0xFF);
        cpu.opcode = 0x0F01;
        cpu.op_7xkk();
        assert_eq!(cpu.registers[0xF].0, 0x00);
    }

    #[test]
    fn test_op_8xy0() {
        let mut cpu = CHIP8::new();

        cpu.registers[0x7].0 = 0xFF;
        cpu.opcode = 0x0A70;
        cpu.op_8xy0();
        assert_eq!(cpu.registers[0xA].0, 0xFF);
    }

    #[test]
    fn test_op_8xy1() {
        let mut cpu = CHIP8::new();

        cpu.registers[0x7].0 = 0xF0;
        cpu.registers[0xA].0 = 0x0F;
        cpu.opcode = 0x07A0;
        cpu.op_8xy1();
        assert_eq!(cpu.registers[0x7].0, 0xF0 | 0x0F);
    }

    #[test]
    fn test_op_8xy2() {
        let mut cpu = CHIP8::new();

        cpu.registers[0x7].0 = 0xF0;
        cpu.registers[0xA].0 = 0x0F;
        cpu.opcode = 0x07A0;
        cpu.op_8xy2();
        assert_eq!(cpu.registers[0x7].0, 0xF0 & 0x0F);
    }

    #[test]
    fn test_op_8xy3() {
        let mut cpu = CHIP8::new();

        cpu.registers[0x7].0 = 0x3B;
        cpu.registers[0xA].0 = 0x8C;
        cpu.opcode = 0x07A0;
        cpu.op_8xy3();
        assert_eq!(cpu.registers[0x7].0, 0x3B ^ 0x8C);
    }

    #[test]
    fn test_op_8xy4() {
        let mut cpu = CHIP8::new();

        cpu.registers[0x7].0 = 0x01;
        cpu.registers[0xA].0 = 0xFF;
        cpu.opcode = 0x07A0;
        cpu.op_8xy4();
        assert_eq!(cpu.registers[0x7].0, 0x0);
        assert_eq!(cpu.registers[0xF].0, 0x1);

        cpu.registers[0x7].0 = 0x0F;
        cpu.registers[0xA].0 = 0xF0;
        cpu.opcode = 0x07A0;
        cpu.op_8xy4();
        assert_eq!(cpu.registers[0x7].0, 0xFF);
        assert_eq!(cpu.registers[0xF].0, 0x0);
    }

    #[test]
    fn test_op_8xy5() {
        let mut cpu = CHIP8::new();

        cpu.registers[0x7].0 = 0xFF;
        cpu.registers[0xA].0 = 0x01;
        cpu.opcode = 0x07A0;
        cpu.op_8xy5();
        assert_eq!(cpu.registers[0x7].0, 0xFE);
        assert_eq!(cpu.registers[0xF].0, 0x1);

        cpu.registers[0x7].0 = 0xFF;
        cpu.registers[0xA].0 = 0x0F;
        cpu.opcode = 0x07A0;
        cpu.op_8xy5();
        assert_eq!(cpu.registers[0x7].0, 0xF0);
        assert_eq!(cpu.registers[0xF].0, 0x1);
    }

    #[test]
    fn test_op_8xy6() {
        let mut cpu = CHIP8::new();

        cpu.registers[0x7].0 = 0xFF;
        cpu.opcode = 0x0700;
        cpu.op_8xy6();
        assert_eq!(cpu.registers[0x7].0, 0xFF >> 1);
        assert_eq!(cpu.registers[0xF].0, 0xFF & 0x1);
    }

    #[test]
    fn test_op_8xy7() {
        let mut cpu = CHIP8::new();

        cpu.registers[0x7].0 = 0x01;
        cpu.registers[0xA].0 = 0xFF;
        cpu.opcode = 0x07A0;
        cpu.op_8xy7();
        assert_eq!(cpu.registers[0x7].0, 0xFE);
        assert_eq!(cpu.registers[0xF].0, 0x1);

        cpu.registers[0x7].0 = 0x0F;
        cpu.registers[0xA].0 = 0xFF;
        cpu.opcode = 0x07A0;
        cpu.op_8xy7();
        assert_eq!(cpu.registers[0x7].0, 0xF0);
        assert_eq!(cpu.registers[0xF].0, 0x1);
    }

    #[test]
    fn test_op_8xye() {
        let mut cpu = CHIP8::new();

        cpu.registers[0x7].0 = 0xFF;
        cpu.opcode = 0x0700;
        cpu.op_8xye();
        assert_eq!(cpu.registers[0x7].0, 0xFF << 1);
        assert_eq!(cpu.registers[0xF].0, 0x1);
    }

    #[test]
    fn test_9xy0() {
        let mut cpu = CHIP8::new();

        cpu.pc = 0x200;
        cpu.registers[0x7].0 = 0xFF;
        cpu.registers[0xA].0 = 0xFF;
        cpu.opcode = 0x07A0;
        cpu.op_9xy0();

        assert_eq!(cpu.pc, 0x200);

        cpu.registers[0x7].0 = 0xFF;
        cpu.registers[0xA].0 = 0xFE;
        cpu.op_9xy0();

        assert_eq!(cpu.pc, 0x202);
    }

    #[test]
    fn test_annn() {
        let mut cpu = CHIP8::new();

        cpu.opcode = 0x7F70;
        cpu.op_annn();

        assert_eq!(cpu.index, 0xF70);
    }

    #[test]
    fn test_bnnn() {
        let mut cpu = CHIP8::new();

        cpu.registers[0x0].0 = 0xFF;
        cpu.opcode = 0x7F00;
        cpu.op_bnnn();

        assert_eq!(cpu.pc, 0xFFF);
    }

    #[test]
    fn test_cxkk() {
        let mut cpu = CHIP8::new();

        cpu.opcode = 0x07FF;

        let tmp = cpu.registers[0x7].0;

        cpu.op_cxkk();

        assert_ne!(cpu.registers[0x7].0, tmp);
    }

    #[test]
    fn test_dxyn() {
        let mut cpu = CHIP8::new();

        cpu.init();

        cpu.index = FONTSET_START_ADDRESS + ((5 * 0) as u16);

        cpu.registers[0x1].0 = 0x0;
        cpu.registers[0x2].0 = 0x0;

        cpu.opcode = 0x0125;

        cpu.op_dxyn();

        assert_eq!(cpu.video[0x0], u32::MAX);
        assert_eq!(cpu.video[0x1], u32::MAX);
        assert_eq!(cpu.video[0x2], u32::MAX);
        assert_eq!(cpu.video[0x3], u32::MAX);

        assert_eq!(cpu.video[0x0 + WIDTH * 1], u32::MAX);
        assert_eq!(cpu.video[0x1 + WIDTH * 1], 0x0);
        assert_eq!(cpu.video[0x2 + WIDTH * 1], 0x0);
        assert_eq!(cpu.video[0x3 + WIDTH * 1], u32::MAX);

        assert_eq!(cpu.video[0x0 + WIDTH * 2], u32::MAX);
        assert_eq!(cpu.video[0x1 + WIDTH * 2], 0x0);
        assert_eq!(cpu.video[0x2 + WIDTH * 2], 0x0);
        assert_eq!(cpu.video[0x3 + WIDTH * 2], u32::MAX);

        assert_eq!(cpu.video[0x0 + WIDTH * 3], u32::MAX);
        assert_eq!(cpu.video[0x1 + WIDTH * 3], 0x0);
        assert_eq!(cpu.video[0x2 + WIDTH * 3], 0x0);
        assert_eq!(cpu.video[0x3 + WIDTH * 3], u32::MAX);

        assert_eq!(cpu.video[0x0 + WIDTH * 4], u32::MAX);
        assert_eq!(cpu.video[0x1 + WIDTH * 4], u32::MAX);
        assert_eq!(cpu.video[0x2 + WIDTH * 4], u32::MAX);
        assert_eq!(cpu.video[0x3 + WIDTH * 4], u32::MAX);
    }

    #[test]
    fn test_ex9e() {
        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0x0;
        cpu.keypad[0x0] = 0x0;

        cpu.pc = 0x200;

        cpu.op_ex9e();

        assert_eq!(cpu.pc, 0x200);

        cpu.keypad[0x0] = 0x1;

        cpu.op_ex9e();

        assert_eq!(cpu.pc, 0x202);
    }

    #[test]
    fn test_exa1() {
        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0x0;
        cpu.keypad[0x0] = 0x0;

        cpu.pc = 0x200;

        cpu.op_exa1();

        assert_eq!(cpu.pc, 0x202);

        cpu.keypad[0x0] = 0x1;

        cpu.op_exa1();

        assert_eq!(cpu.pc, 0x202);
    }

    #[test]
    fn test_fx07() {
        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0x0;
        cpu.delay_timer = 0xFF;

        cpu.op_fx07();

        assert_eq!(cpu.registers[0x7].0, 0xFF);
    }

    #[test]
    fn test_fx0a() {
        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0x0;

        cpu.keypad[0x4] = 0x1;

        cpu.op_fx0a();

        assert_eq!(cpu.registers[0x7].0, 0x4);
    }

    #[test]
    fn test_fx15() {
        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0xFF;

        cpu.op_fx15();

        assert_eq!(cpu.delay_timer, 0xFF);
    }

    #[test]
    fn test_fx18() {
        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0xFF;

        cpu.op_fx18();

        assert_eq!(cpu.sound_timer, 0xFF);
    }

    #[test]
    fn test_fx1e() {
        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0x1;

        cpu.op_fx1e();

        assert_eq!(cpu.index, 0x1);

        cpu.op_fx1e();

        assert_eq!(cpu.index, 0x2);
    }

    #[test]
    fn test_fx29() {
        let mut cpu = CHIP8::new();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0x1;

        cpu.op_fx29();

        assert_eq!(cpu.index, FONTSET_START_ADDRESS + (5 * 1))
    }

    #[test]
    fn test_fx33() {
        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0x33;

        cpu.index = 0x0;

        cpu.op_fx33();

        assert_eq!(cpu.memory[cpu.index as usize], 0x0);
        assert_eq!(cpu.memory[1 + cpu.index as usize], 0x5);
        assert_eq!(cpu.memory[2 + cpu.index as usize], 0x1);
    }

    #[test]
    fn test_fx55() {
        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0x5;
        cpu.index = 0x0;
        cpu.registers[0x0].0 = 0x1;
        cpu.registers[0x1].0 = 0x2;
        cpu.registers[0x2].0 = 0x3;
        cpu.registers[0x3].0 = 0x4;
        cpu.registers[0x4].0 = 0x5;

        cpu.op_fx55();

        assert_eq!(&cpu.memory[0..5], [0x1, 0x2, 0x3, 0x4, 0x5]);
    }

    #[test]
    fn test_fx65() {
        let mut cpu = CHIP8::new();
        cpu.init();

        cpu.opcode = 0x0700;
        cpu.registers[0x7].0 = 0x5;

        cpu.index = FONTSET_START_ADDRESS;

        cpu.op_fx65();

        assert_eq!(cpu.registers[0x0].0, 0xF0);
        assert_eq!(cpu.registers[0x1].0, 0x90);
        assert_eq!(cpu.registers[0x2].0, 0x90);
        assert_eq!(cpu.registers[0x3].0, 0x90);
        assert_eq!(cpu.registers[0x4].0, 0xF0);
    }
}
