mod selections;
mod properties;
use crate::properties::property_structure::CarProperty;
use crate::selections::ui::run_menu;
fn main() {
    println!("Beginning of the automobile telementary system!");
   if let Some(selected_model) =  run_menu(){
   let car_model =  CarProperty::from_model(&selected_model);
   println!("{:#?}", car_model);
   }
}
