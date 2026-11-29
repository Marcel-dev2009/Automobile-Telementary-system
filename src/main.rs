mod selections;
mod properties;
use inquire::{InquireError, Select};
use crate::properties::property_structure::{CarProperty, TelementaryState};
use crate::selections::tui::{run_menu, launch_ratatui, CarMode};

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
        launch_ratatui(CarMode::Driving, &car_model, &mut telemetry);
        } else if res == "Idle Car" {
        launch_ratatui(CarMode::Idle, &car_model, &mut telemetry);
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
