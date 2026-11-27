
use inquire::{InquireError, Select};
use crate::selections::terminal_theme::_burgundy_theme;
pub fn run_menu () -> Option<String>{
let parent_companies:Vec<&str> = vec!["Mercedes-Benz","Bayerische Motoren Werke"];

 let result: Result<&str, inquire::InquireError> = Select::new("Choose Parent Company!", parent_companies).with_render_config(_burgundy_theme()).prompt();
 match result {
  Ok(res) => {
   if res == "Mercedes-Benz" {
    let result = choose_mercedes_model();   
    result.ok() 
   } else if res == "Bayerische Motoren Werke" {
     let result = choose_bmw_model();
     result.ok()
   } else {
    println!("No parent Company chosen");
    None
   }
  }
  Err(_) => {
  println!("Prompt was cancelled or an error occured!");
  None
  }
 }
}

pub fn choose_mercedes_model() -> Result<String, InquireError>{
    let mercedes_models:Vec<&str> = vec!["Mercedes-Benz S-Class", "Mercedes-Benz C-Class", "Mercedes-Benz E-Class", "Mercedes-Benz GLC", "Mercedes-Benz CLA"];
    let result = Select::new("Choose a model", mercedes_models).prompt()?;
     println!("You chose {}", result);
     Ok(result.to_string())
    }
 pub fn choose_bmw_model() -> Result<String, InquireError>{
   let bmw_models:Vec<&str> = vec!["BMW 3 Series", "BMW 5 Series", "BMW X3 (Luxury SUV)", "BMW X5 (Midsize Luxury SUV)", "BMW 7 Series (Full-Size Flagship Sedan)"];
    let result = Select::new("Choose a model", bmw_models).prompt()?;
     println!("You chose {}", result);
     Ok(result.to_string())
    }