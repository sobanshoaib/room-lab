use esp_idf_dht;
use esp_idf_svc::hal::gpio::*;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::delay::FreeRtos;


fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take().unwrap();
    let pins = peripherals.pins;

    //temperature and humidity sensor
    let mut temp_sensor = PinDriver::input_output_od(pins.gpio13, Pull::Down).unwrap();
    FreeRtos::delay_ms(1000);

    //motion sensor
    let motion_sensor = PinDriver::input(pins.gpio14, Pull::Down).unwrap();
    let mut motion_led = PinDriver::output(pins.gpio12).unwrap();

    loop {
        let temp_value = esp_idf_dht::read(&mut temp_sensor).unwrap();
        log::info!("humidity = {} %, temperature = {} °C", temp_value.humidity, temp_value.temperature);

        if motion_sensor.is_high() {
            motion_led.set_high().unwrap();
        } else {
            motion_led.set_low().unwrap();
        }
        FreeRtos::delay_ms(5000);
    }


}