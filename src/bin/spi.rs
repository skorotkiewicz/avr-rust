#![no_std]
#![no_main]

use panic_halt as _;

// MAX7219 register addresses
const REG_DECODEMODE: u8  = 0x09;
const REG_INTENSITY: u8   = 0x0A;
const REG_SCANLIMIT: u8   = 0x0B;
const REG_SHUTDOWN: u8    = 0x0C;
const REG_DISPLAYTEST: u8 = 0x0F;

/// Send a 16-bit word to the MAX7219 via bit-banged SPI.
/// Word format: [address:8][data:8], MSB first.
fn max7219_send(
    din: &mut impl embedded_hal::digital::OutputPin,
    clk: &mut impl embedded_hal::digital::OutputPin,
    cs:  &mut impl embedded_hal::digital::OutputPin,
    register: u8,
    data: u8,
) {
    cs.set_low().ok();

    let word: u16 = ((register as u16) << 8) | (data as u16);
    for i in (0..16).rev() {
        if word & (1 << i) != 0 {
            din.set_high().ok();
        } else {
            din.set_low().ok();
        }
        clk.set_high().ok();
        clk.set_low().ok();
    }

    cs.set_high().ok();
}

/// Display a u32 on the 8-digit 7-segment display.
/// Leading zeros are blanked; zero itself is displayed as "0".
fn display_number(
    din: &mut impl embedded_hal::digital::OutputPin,
    clk: &mut impl embedded_hal::digital::OutputPin,
    cs:  &mut impl embedded_hal::digital::OutputPin,
    num: u32,
) {
    const BLANK: u8 = 0x0F; // blank in BCD decode mode

    // Extract each decimal digit (index 0 = least significant)
    let mut digits = [0u8; 8];
    let mut temp = num;
    for i in 0..8 {
        digits[i] = (temp % 10) as u8;
        temp /= 10;
    }

    // Write digit registers 1–8, blanking leading zeros
    // Register 1 = rightmost digit, Register 8 = leftmost digit
    let mut leading = true;
    for i in (0..8).rev() {
        let reg = (i + 1) as u8;
        if leading && digits[i] == 0 && i > 0 {
            max7219_send(din, clk, cs, reg, BLANK);
        } else {
            max7219_send(din, clk, cs, reg, digits[i]);
            leading = false;
        }
    }
}

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);

    // --- MAX7219 pin setup ---
    let mut din = pins.d7.into_output(); // DIN
    let mut cs  = pins.d8.into_output(); // CS / LOAD
    let mut clk = pins.d9.into_output(); // CLK

    cs.set_high(); // .ok();
    clk.set_low(); // .ok();

    // --- MAX7219 initialization ---
    max7219_send(&mut din, &mut clk, &mut cs, REG_SHUTDOWN,    0x01); // Exit shutdown
    max7219_send(&mut din, &mut clk, &mut cs, REG_DECODEMODE,  0xFF); // BCD decode all 8 digits
    max7219_send(&mut din, &mut clk, &mut cs, REG_SCANLIMIT,   0x07); // Scan digits 0–7
    max7219_send(&mut din, &mut clk, &mut cs, REG_INTENSITY,   0x08); // Mid brightness (0x00–0x0F)
    max7219_send(&mut din, &mut clk, &mut cs, REG_DISPLAYTEST, 0x00); // Normal operation

    // Clear display
    for reg in 1u8..=8 {
        max7219_send(&mut din, &mut clk, &mut cs, reg, 0x0F);
    }

    // --- Main loop: count up every second ---
    let mut counter: u32 = 0;

    loop {
        display_number(&mut din, &mut clk, &mut cs, counter);
        counter = counter.wrapping_add(1);
        arduino_hal::delay_ms(1000);
    }
}
