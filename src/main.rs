use esp_idf_dht;
use esp_idf_svc::hal::gpio::*;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::delay::FreeRtos;


fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take().unwrap();
    let pins = peripherals.pins;
    let mut sensor = PinDriver::input_output_od(pins.gpio13, Pull::Down).unwrap();
    FreeRtos::delay_ms(1000);

    loop {
        let value = esp_idf_dht::read(&mut sensor).unwrap();
        log::info!("humidity = {} %, temperature = {} °C", value.humidity, value.temperature);
        FreeRtos::delay_ms(5000);
    }


}