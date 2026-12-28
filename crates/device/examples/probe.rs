//! Diagnóstico: mostra os ajustes atuais do G920. Só faz leituras.
use wheel_device::{g920, hidpp, Finder};

fn main() -> Result<(), String> {
    let device = Finder::default()
        .open(g920::VENDOR_ID, g920::PID_HID, hidpp::USAGE_PAGE, hidpp::USAGE)?
        .ok_or("G920 não encontrado em modo PC")?;
    let wheel = hidpp::Wheel::connect(device)?;
    println!("rotação: {}°, força: {}%", wheel.range()?, wheel.strength()?);
    Ok(())
}
