
use inquire::{InquireError, Select};
use crate::selections::terminal_theme::_burgundy_theme;
use std::time::Duration;
use crossterm::event::{self, Event::{self}, KeyCode, KeyEventKind};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Paragraph},
};
pub enum CarMode {
    Driving,
    Idle,
}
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

pub fn launch_ratatui(mode:CarMode){
 let mut terminal = ratatui::init();
 loop {
     terminal
     .draw(|frame| {
      let screen_area = frame.area();
      let chunks = Layout::default()
      .direction(Direction::Vertical)
      .constraints([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(3),
      ]).split(screen_area);
      let header = Paragraph::new("AUTOMOBILE TELEMENTARY SYSTEM").block(Block::bordered().title("Header"));

      let info_body = match mode {
        CarMode::Driving => "INFO: CAR IS ON DRIVE MODE",
        CarMode::Idle => "INFO: CAR MODE IS ON IDLE MODE",
      };
      let body_text = Paragraph::new(info_body).block(Block::bordered().title("Live Telemetry"));
      let footer = Paragraph::new("press [q] to stop execution and return to car mode").block(Block::bordered().title("Controls")); 
      frame.render_widget(header, chunks[0]);
      frame.render_widget(body_text, chunks[1]);
      frame.render_widget(footer, chunks[2]);
     }).expect("Failed to draw frames");
     if event::poll(Duration::from_millis(100)).unwrap_or(false){
     if let Ok(Event::Key(key)) = event::read(){
     if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q'){
      break;
     }
     }
     }
 }
 ratatui::restore(); 
}