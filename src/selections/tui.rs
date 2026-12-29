use inquire::{InquireError, Select};
use crate::{MAX_TEMPT, ROOM_TEMPT, SPEED_CONVERSION_FACTOR, TEMPT_CONVERSION_FACTOR, properties::property_structure::TelementaryState, selections::terminal_theme::_burgundy_theme};
use std::{time::{Duration, Instant}, vec};
use ratatui::{style::{Color, Style}};
use crossterm::event::{self, Event::{self}, KeyCode, KeyEventKind};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Paragraph, Gauge},
};

pub enum CarMode {
    Driving,
    Idle,
}
struct StopWatch {
  start_time:Option<Instant>,
  accumulated:Duration,
  laps:Vec<Duration>
}
impl StopWatch {
    fn new(&mut self) -> Self {
      Self {
        start_time:None,
        accumulated:Duration::ZERO,
        laps:Vec::new()
      }
    }
    fn toggle (&mut self){
      if let Some(start) = self.start_time.take(){
        self.accumulated += start.elapsed()
      } else {
          self.start_time = Some(Instant::now())
      }
    }
    fn reset(&mut self) {
     self.start_time = None;
     self.accumulated = Duration::ZERO;
     self.laps.clear();    
    }
    fn elapsed(&self) -> Duration {
     match self.start_time {
         Some(start) => self.accumulated + start.elapsed(),
         None => self.accumulated,
     }
    }
    fn record_lap(&mut self) {
      let current = self.elapsed();
      if current > Duration::ZERO{
        self.laps.push(current);
      }
    
    }
      fn is_running(&self) -> bool {
       self.start_time.is_some()
      }
}
fn format_duration(d:Duration) -> String {
  let total_millis = d.as_millis();
  let minutes = (total_millis / 60_000) % 60;
  let seconds = (total_millis /  1000)  % 60;
  let hundreths = (total_millis / 1000) / 10; 
  format!("{:2}:{:2}.{:2}", minutes, seconds, hundreths)
}
// consttelemetry.max_speed:f64 = 220.0;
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

pub fn launch_ratatui(mode:CarMode, telemetry:&mut TelementaryState){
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
      Constraint::Percentage(25),
      Constraint::Percentage(50),
      Constraint::Percentage(25),
     ]).split(chunks[1]);
     // Left row split
     let left_row = Layout::default()
     .direction(Direction::Vertical)
     .constraints([
      Constraint::Percentage(25), // speed
      Constraint::Percentage(25),  // rpm
      Constraint::Percentage(50), //battery-life Informatics split middle chunks 2
    ]).split(middle_chunk[0]);
  // Right row split
    let acc_diff_split = Layout::default()
  .direction(Direction::Vertical)
  .constraints([
    Constraint::Percentage(50),
    Constraint::Percentage(50),
  ]).split(middle_chunk[1]);
  let battery_tyre_split = Layout::default()
  .direction(Direction::Horizontal)
  .constraints([
    Constraint::Percentage(50),
    Constraint::Percentage(50),
  ]).split(left_row[2]);
  let guage_split = Layout::default()
  .direction(Direction::Vertical)
  .constraints([
    Constraint::Percentage(25),
    Constraint::Percentage(25),
    Constraint::Percentage(50)
  ]).split(middle_chunk[2]);
  // center row split

  // Calcualtions
   telemetry.motion_event(); // This function implements the interactivity of the gauges and meters
   telemetry.motion_with_time();
      // widgets
      let rpm = Gauge::default()
      .gauge_style(if telemetry.rpm >= (telemetry.max_rpm - 60.0){
        Color::Red
      } else {
        Color::Cyan
      })
      .label(format!("{} / {} ", telemetry.rpm, telemetry.max_rpm))
      .block(Block::bordered().title("RPM Gauge").border_style(burgundy))
      .ratio((telemetry.rpm / telemetry.max_rpm).clamp(0.0, 1.0))
      .use_unicode(true);
      
      let speed_meter = Gauge::default()
      .gauge_style(if telemetry.speed_mps >= telemetry.max_speed {
        Color::Red
      } else{
        Color::Cyan
      })
      .label(format!("{} / {} (m/s) || {} / {} (km/h)", telemetry.speed_mps,telemetry.max_speed, (telemetry.speed_mps * SPEED_CONVERSION_FACTOR), (telemetry.max_speed * SPEED_CONVERSION_FACTOR)))
      .block(Block::bordered().title("Speedometer").border_style(burgundy))
      .ratio(telemetry.speed_mps /telemetry.max_speed) // The bar built
      .use_unicode(true);
      let battery_life = Paragraph::new("BATTERY_CAPACITY")
      .style(cyan_text)
      .block(Block::bordered().title("BATTERY AND TYRE PRESSURE (PSI)").border_style(burgundy));
        let mode_info = match mode {
        CarMode::Driving => "INFO: CAR IS ON DRIVE MODE",
        CarMode::Idle => "INFO: CAR MODE IS ON IDLE MODE",
      };
    let timer = Paragraph::new("Timer")
    .style(Color::Cyan);
    
      let dash_board = Paragraph::new(mode_info.to_string())
      .style(cyan_text)
      .block(Block::bordered().title("Dashboard").border_style(burgundy));

   
      let acceleration_header = Paragraph::new("Acceleration Curve")
      .style(cyan_text)
      .block(Block::bordered().title("Accleration and torque difffrentials").border_style(burgundy));

      let footer = Paragraph::new("press [q] to stop execution and return to car mode").block(Block::bordered().title("Controls")); 
    let tyre_pressure_monitor = Paragraph::new("PSI monitor").style(cyan_text).block(Block::bordered().border_style(burgundy).title("Tyre Pressure Monitor"));
     let temperature_gauge = Gauge::default()
     .block(Block::bordered().title("Temperature scale").border_style(burgundy))  
     .ratio(if telemetry.engine_tempt < MAX_TEMPT {
      telemetry.engine_tempt / MAX_TEMPT
     } else {
         0.0
     })
     .label( if telemetry.engine_tempt < MAX_TEMPT {
      format!("{} / {} () || {} / {} (K)", telemetry.engine_tempt, MAX_TEMPT, telemetry.engine_tempt + TEMPT_CONVERSION_FACTOR, MAX_TEMPT + TEMPT_CONVERSION_FACTOR)
     } else {
        String::from("Vehicle Engine approching critical Temperature!")
     })
   
     .gauge_style(if telemetry.engine_tempt >= MAX_TEMPT {
      Color::Red
     } else {
      Color::Cyan
     })
     .use_unicode(true);
     let fuel_gauge= Gauge::default()
     .block(Block::bordered().title("Fuel Meter").border_style
     (burgundy)).gauge_style(Color::Cyan)
     .ratio(0.6)
     .use_unicode(true);
     let diffrential_vectoring= Paragraph::new("Vector Difffrentials")
     .style(cyan_text)
     .block(Block::bordered().border_style(burgundy).title("Accleration curve"));
      frame.render_widget(dash_board, chunks[0]);
           // frame.render_widget(body_text, chunks[1]);
      frame.render_widget(footer, chunks[2]);
      frame.render_widget(rpm, left_row[0]);
      frame.render_widget(speed_meter, left_row[1]);
      frame.render_widget(acceleration_header, acc_diff_split[0]);
      frame.render_widget(battery_life, battery_tyre_split[0]);
      frame.render_widget(tyre_pressure_monitor, battery_tyre_split[1]);
      frame.render_widget(temperature_gauge, guage_split[0]);
      frame.render_widget(fuel_gauge, guage_split[1]);
      frame.render_widget(timer, guage_split[2]);
      frame.render_widget(diffrential_vectoring, acc_diff_split[1]);
     }).expect("Failed to draw frames");
  
     if event::poll(Duration::from_millis(100)).unwrap_or(false) {
     if let Ok(Event::Key(key)) = event::read() {
     if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
      break;
     }
     }
  }
 }
 ratatui::restore(); 
}