```sh
rustup toolchain install nightly
rustup override set nightly
```

```sh
sudo pacman -S avr-gcc avr-libc avrdude
cargo install ravedude
```

```sh
cargo generate --git https://github.com/Rahix/avr-hal-template.git --name my-avr-project
```

```sh
cargo build --bin spi --release
# cargo run --bin spi --release
ravedude -P /dev/ttyUSB0 target/avr-none/release/spi.elf
```
