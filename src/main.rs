mod selections;
mod properties;
use inquire::{InquireError, Select};
use crate::properties::property_structure::{CarProperty, TelementaryState};
use crate::selections::tui::{run_menu, launch_ratatui, CarMode};
pub const SPEED_CONVERSION_FACTOR:f64 = 18.0 / 5.0;
pub const ROOM_TEMPT:f64 = 26.4;
pub const  MAX_TEMPT:f64 = 90.2;
pub const TEMPT_CONVERSION_FACTOR:f64 = 273.16;
fn main() {
   println!("Beginning of the automobile telementary system!");
   if let Some(selected_model) =  run_menu(){
   let car_model =  CarProperty::from_model(&selected_model);
   let mut telemetry = TelementaryState::new(&car_model);
   println!("{:#?}", car_model);
     loop {
    let car_menu:Vec<&str> = vec!["Start Engine", "Idle Car", "Exit"];
    let result: Result<&str, InquireError> = Select::new("Select Car menu", car_menu).prompt();
    match result {
        Ok(res) => {
        if res == "Start Engine" {
        launch_ratatui(CarMode::Driving,  &mut telemetry);
        } else if res == "Idle Car" {
        launch_ratatui(CarMode::Idle,  &mut telemetry);
        } else if res == "Exit" {
            break;
        }
        },
        Err(_) => {
            println!("Program exit/termination");
            break;
        }
    }
     }
   }
}
