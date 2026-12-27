use std::time::Duration;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};

use crate::{MAX_TEMPT, ROOM_TEMPT};
#[derive(Debug)]
enum DriveTrainLayout {
   Awd, // All wheel drive
   Rwd, // Rear wheel drive
    Fwd, // front wheel drive
    None, // 
}
#[derive(Debug)]
pub struct CarProperty {
  engine_type: String,
  weight: f64, // in Kg
  peak_horsepower: f64,
  idle_rpm:f64,
  max_rpm:f64,
  max_speed:f64,
  gear_ration:f64,
  drive_train_layout:DriveTrainLayout,
  battery_capacity:f64,
 
}
impl CarProperty {
 pub fn from_model(model_name:&str) -> Self {
match model_name {
  "Mercedes-Benz S-Class" => Self {
      engine_type: String::from("3.0L Turbo Inline-6 (Mild-Hybrid)"),
      weight: 2150.0,
      peak_horsepower: 442.0,
      idle_rpm: 650.0,
      max_rpm: 6500.0,
      max_speed: 69.44, // 250 km/h (electronically limited)
      gear_ration:3.07, // standard 9G-TRONIC final drive ratio; individual gear ratios span 5.35 in 1st gear down to 0.60 in 9th gear)
      drive_train_layout:DriveTrainLayout::Awd, // 4MATIC 
      battery_capacity:0.9, // in kWh - 48 volt EQ boost mild-hybrid lithium ion battery note that the S 580e plug-in hybrid version jumps to 21.96 kWh 
  },
  "Mercedes-Benz C-Class" => Self { 
          engine_type:String::from("2.0L Turbo Inline-4 Mild-Hybrid"), 
          weight: 1735.0,
          peak_horsepower: 255.0, //hp
              idle_rpm: 600.0,
          max_rpm: 6500.0,
          max_speed: 69.44, // 250 km/h (210 km/h / 58.33 m/s on standard US all-season tires)
          gear_ration: 2.87, // final drive ratio
          drive_train_layout:DriveTrainLayout::Rwd,
          battery_capacity:0.9
},
 "Mercedes-Benz E-Class" => Self {
  engine_type: String::from("2.0L Turbo Inline-4 Mild-Hybrid"),
  weight: 1905.0,
  peak_horsepower:255.0,
      idle_rpm: 600.0,
  max_rpm: 6500.0,
  max_speed: 69.44, // 250 km/h
  gear_ration:3.07,

  drive_train_layout:DriveTrainLayout::Awd,
  battery_capacity:0.9
 },
 "Mercedes-Benz GLC" => Self{
    engine_type:String::from("2.0L Turbo Inline-4 Mild-Hybrid"),
    weight:1975.0,
    peak_horsepower:255.0,
        idle_rpm: 600.0,
    max_rpm: 6500.0,
    max_speed: 66.67, // 240 km/h (SUV aerodynamic/tire limiter)
    gear_ration:3.27,
    drive_train_layout:DriveTrainLayout::Awd,
    battery_capacity:0.9
 },
 "Mercedes-Benz CLA" => Self {
          engine_type:String::from("2.0L Turbo Inline-4 Mild-Hybrid"),
          weight:1560.0,
          peak_horsepower:221.0,
          idle_rpm: 600.0,
          max_rpm: 6500.0,
          max_speed: 69.44, // 250 km/h (CLA 250 European spec; 209 km/h / 58.06 m/s US spec)
          gear_ration:3.46,
          drive_train_layout:DriveTrainLayout::Fwd,
          battery_capacity:0.9
 },
 "BMW 3 Series" => Self {
  engine_type: String::from("2.0L TwinPower Turbo Inline-4"),
  weight: 1604.0,
  peak_horsepower:255.0,
      idle_rpm: 600.0,
  max_rpm: 7000.0,
  max_speed: 69.44, // 250 km/h (with performance tires; 210 km/h / 58.33 m/s standard)
  gear_ration:2.81,
  drive_train_layout:DriveTrainLayout::Rwd,
  battery_capacity:0.8
 },
 "BMW 5 Series" => Self {
    engine_type: String::from("2.0L TwinPower Turbo Inline-4 Mild-Hybrid"), 
    weight:1833.0,
    peak_horsepower:255.0,
        idle_rpm: 620.0,
    max_rpm: 7000.0,
    max_speed: 69.44, // 250 km/h
    gear_ration:3.08,
    drive_train_layout:DriveTrainLayout::Rwd,
    battery_capacity:0.9     
 },
 "BMW X3 (Luxury SUV)" => Self {
    engine_type: String::from("2.0L TwinPower Turbo Inline-4 Mild-Hybrid"), 
    weight:1935.0,
    peak_horsepower:255.0,
        idle_rpm: 620.0,
    max_rpm: 7000.0,
    max_speed: 66.67, // 240 km/h (xDrive30i top speed)
    gear_ration:3.38,
    drive_train_layout:DriveTrainLayout::Awd,
    battery_capacity:0.9     
 },
 "BMW X5 (Midsize Luxury SUV)" => Self {
    engine_type: String::from("3.0L TwinPower Turbo Inline-6 Mild-Hybrid"), 
    weight:2200.0,
    peak_horsepower:375.0,
    idle_rpm: 800.0,
    max_rpm: 7000.0,
    max_speed: 69.44, // 250 km/h (with M Sport / performance tires; 210 km/h / 58.33 m/s standard)
    gear_ration:3.15,
    drive_train_layout:DriveTrainLayout::Rwd,
    battery_capacity:0.9     
 },
 "BMW 7 Series (Full-Size Flagship Sedan)" => Self {
    engine_type: String::from("3.0L TwinPower Turbo Inline-6 Mild-Hybrid"), 
    weight:2175.0,
    peak_horsepower:375.0,
        idle_rpm: 850.0,
    max_rpm: 7000.0,
    max_speed: 69.44, // 250 km/h (electronically limited)
    gear_ration:3.08,
    drive_train_layout:DriveTrainLayout::Rwd,
    battery_capacity:0.9     
 },
 _ => Self {
          engine_type:String::from("No Engine Installed"),
          weight:0.00,
          peak_horsepower:0.00,
              idle_rpm: 0.0,
          max_rpm: 0.0,
          max_speed: 0.0,
          gear_ration:0.00,
          drive_train_layout:DriveTrainLayout::None,
          battery_capacity:0.00
 }


 }
 // after using a car model, I think here's the good place to ask the question
 // because we already know the model we're working with I think here's a good point

}
}

#[derive(Debug)]
pub struct TelementaryState {
 pub speed_mps: f64,
 pub current_gear:u8, // moves from 1 up to 8 or 9
 pub rpm: f64,
 pub  max_rpm:f64,
 pub max_speed:f64,
 pub wheel_torque:[f64; 4],
 pub engine_tempt: f64,
 pub  tyre_pressure:[f64; 4], // considers all four tyres starting from idle point
 pub battery_soc: f64,
 pub elapsed_time:f64, // in seconds, this helps me calculate accerlation curve 
}
impl TelementaryState {
   pub fn new (car:&CarProperty) -> Self {
    Self { 
      speed_mps: 0.0,
      current_gear: 1,
      rpm: car.idle_rpm, 
      max_rpm: car.max_rpm,
      max_speed: car.max_speed,
      wheel_torque: [0.0; 4], 
      engine_tempt: ROOM_TEMPT,
      tyre_pressure: [33.0; 4],
      battery_soc: 95.0,    
      elapsed_time: 0.00,
          
      }
   }
  pub fn motion_event (&mut self){
   if event::poll(Duration::from_millis(100)).unwrap_or(false){
        if let Ok(Event::Key(key)) = event::read() {
        if key.kind == KeyEventKind::Press && key.code == KeyCode::Up {
       self.rpm = (self.rpm + 300.0).clamp(0.0, self.max_rpm- 50.0);
       self.speed_mps = (((self.speed_mps + 4.1) * 100.0).round() / 100.0)
       .clamp(0.0, self.max_speed);
    } else if key.kind == KeyEventKind::Press && key.code == KeyCode::Down {
      self.rpm = (self.rpm - 150.0).clamp(0.0, self.rpm);
      self.speed_mps = (((self.speed_mps- 2.05) * 100.0).round() / 100.0)
      .clamp(0.0, self.speed_mps);
    }
    }
   }
  }
  pub fn motion_with_time(&mut self) {
    loop {
    self.elapsed_time += 0.5;
    self.engine_tempt = (((self.engine_tempt + 0.01) * 100.0).round() / 100.0).clamp(self.engine_tempt, MAX_TEMPT);
    self.rpm += 0.75;
    if self.elapsed_time >= 10.0 {
    break;
    }
    if self.engine_tempt == MAX_TEMPT {
    self.engine_tempt = self.engine_tempt - 0.5;
    }
}
  }
   
}

