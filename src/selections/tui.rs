
use inquire::{InquireError, Select};
use crate::{properties::property_structure::{CarProperty, TelementaryState}, selections::terminal_theme::_burgundy_theme};
use std::{time::Duration, vec};
use ratatui::{style::{Color, Style}, symbols::Marker};
use std::f64::consts::PI;
use crossterm::event::{self, Event::{self}, KeyCode, KeyEventKind};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Paragraph, canvas::{Canvas, Line, Points}},
};

pub enum CarMode {
    Driving,
    Idle,
}
const MAX_RPM:f64 = 7500.0;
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

pub fn launch_ratatui(mode:CarMode, model:&CarProperty, telemetry:&TelementaryState){
 let mut terminal = ratatui::init();
 loop {
     terminal
     .draw(|frame| {
      let screen_area = frame.area();
      let burgundy = Style::default().fg(Color::Rgb(153, 27, 54,));
      let cyan_text = Style::default().fg(Color::Cyan);
      // Base Split
      let chunks = Layout::default()
      .direction(Direction::Vertical)
      .constraints([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(3),
      ]).split(screen_area);
      // Middle Split
         let middle_chunk = Layout::default()
     .direction(Direction::Horizontal).constraints([
      Constraint::Percentage(50),
      Constraint::Percentage(25),
      Constraint::Percentage(25),
     ]).split(chunks[1]);
     // Left row split
     let left_row = Layout::default()
     .direction(Direction::Vertical)
     .constraints([
      Constraint::Percentage(33), // speed
      Constraint::Percentage(33),  // rpm
      Constraint::Percentage(34), //battery-life Informatics split middle chunks 2
    ]).split(middle_chunk[0]);
  // Right row split
  let guage_split = Layout::default()
  .direction(Direction::Vertical)
  .constraints([
    Constraint::Percentage(50),
    Constraint::Percentage(50)
  ]).split(middle_chunk[2]);
  // center row split
  let acc_diff_split = Layout::default()
  .direction(Direction::Vertical)
  .constraints([
    Constraint::Percentage(50),
    Constraint::Percentage(50),
  ]).split(middle_chunk[1]);
      // Widgets 
      let ratio: f64 = (telemetry.rpm / MAX_RPM).clamp(0.00, 1.00);
       let angle = PI * (1.00 - ratio);
       let radius = 25.0;
       let tip_x = radius * angle.cos();
       let tip_y = radius * angle.sin();
       let mut thick_arc = Vec::new();
       for r in [26.0, 27.0, 28.0, 29.0, 30.0] {
        for step in 0..=150 {
          let progress = step as f64 / 150.0;
          let theta = PI * progress;
           thick_arc.push((r * theta.cos(), r * theta.sin()));
        }
       }
      let rpm = Canvas::default()
      .marker(Marker::HalfBlock)
      .x_bounds([-50.0, 50.0])
      .y_bounds([-10.0, 50.0])
      .paint(|ctx| {
        ctx.draw(&Line {
          x1:-30.0,
          y1:0.00,
          x2:30.0,
          y2:0.0,
          color: Color::Rgb(128, 0, 32),
        });
        ctx.draw(&Line {
          x1:0.0,
          y1:0.0,
          x2:tip_x,
          y2:tip_y,
          color: Color::Green
        });
        ctx.draw(&Points {
          coords: &thick_arc,
          color:Color::LightRed
        });
       /*   for y_offset in [-1.0, 0.0, 1.0]{
         ctx.draw( &Line {
          x1: -30.0,
          y1:y_offset,
          x2: 30.00,
          y2: y_offset,
          color: Color::DarkGray,
         }); */
       
      });
      
      let speed_guage = Paragraph::new("SPEED GUAGE")
      .style(cyan_text)
      .block(Block::bordered().title("SPEED").border_style(burgundy));

      let battery_life = Paragraph::new("BATTERY_CAPACITY")
      .style(cyan_text)
      .block(Block::bordered().title("BATTERY AND TYRE PRESSURE (PSI)").border_style(burgundy));

      let header = Paragraph::new("AUTOMOBILE TELEMENTARY SYSTEM")
      .style(cyan_text)
      .block(Block::bordered().title("Header").border_style(burgundy));
/* 
      let info_body = match mode {
        CarMode::Driving => "INFO: CAR IS ON DRIVE MODE",
        CarMode::Idle => "INFO: CAR MODE IS ON IDLE MODE",
      };   */
      let acceleration_header = Paragraph::new("Acceleration Curve")
      .style(cyan_text)
      .block(Block::bordered().title("Accleration and torque difffrentials").border_style(burgundy));
  /*     let body_text = Paragraph::new(info_body)
      .style(cyan_text)
      .block(Block::bordered().title("Live Telemetry").border_style(burgundy)); */
      let footer = Paragraph::new("press [q] to stop execution and return to car mode").block(Block::bordered().title("Controls")); 

     let temperature_guage = Paragraph::new("Temperature guage")
     .style(cyan_text)
     .block(Block::bordered().border_style(burgundy).title("Temperature guage"));
     let fuel_guage= Paragraph::new("Fuel guage")
     .style(cyan_text)
     .block(Block::bordered().border_style(burgundy).title("Fuel guage"));
     let diffrential_vectoring= Paragraph::new("Vector Difffrentials")
     .style(cyan_text)
     .block(Block::bordered().border_style(burgundy).title("Accleration curve"));
      frame.render_widget(header, chunks[0]);
      // frame.render_widget(body_text, chunks[1]);
      frame.render_widget(footer, chunks[2]);
      frame.render_widget(rpm, left_row[0]);
      frame.render_widget(speed_guage, left_row[1]);
      frame.render_widget(acceleration_header, middle_chunk[1]);
      frame.render_widget(battery_life, left_row[2]);
      frame.render_widget(temperature_guage, guage_split[0]);
      frame.render_widget(fuel_guage, guage_split[1]);
      frame.render_widget(diffrential_vectoring, acc_diff_split[1]);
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