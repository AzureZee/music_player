use std::{fmt::Debug, sync::{Arc, atomic::{AtomicUsize, Ordering}}, time::Duration};

use crate::event::{AppEvent, Event, EventHandler};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{Event as CrosstermEvent, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
};
use rodio::{OutputStream, OutputStreamBuilder, Sink, Source, source::SineWave};

#[derive(Debug)]
pub struct Audio {
    pub inner: f32,
}

impl From<f32> for Audio {
    fn from(inner: f32) -> Self {
        Self { inner }
    }
}

/// Application.
pub struct App {
    /// Is the application running?
    pub running: bool,
    /// Counter.
    pub counter: u8,
    pub sink: Option<Sink>,
    pub list:Vec<f32>,
    /// Event handler.
    pub events: EventHandler,
    _stream_handle: Option<OutputStream>,
}

impl Debug for App {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("App")
            .field("running", &self.running)
            .field("counter", &self.counter)
            .field("events", &self.events)
            .finish()
    }
}

impl Default for App {
    fn default() -> Self {
        Self {
            running: true,
            sink: None,
            list:Vec::new(),
            counter: 0,
            events: EventHandler::new(),
            _stream_handle: None,
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> color_eyre::Result<Self> {
        let handle = OutputStreamBuilder::open_default_stream()?;
        let sink = rodio::Sink::connect_new(handle.mixer());
        Ok(Self {
            sink: Some(sink),
            _stream_handle: Some(handle),
            ..Default::default()
        })
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn handle_events(&mut self) -> color_eyre::Result<()> {
        match self.events.next()? {
            Event::Tick => self.tick(),
            Event::Crossterm(event) => match event {
                CrosstermEvent::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    self.handle_key_event(key_event)?
                }
                _ => {}
            },
            Event::App(app_event) => match app_event {
                AppEvent::Increment => self.increment_counter(),
                AppEvent::Decrement => self.decrement_counter(),
                AppEvent::Quit => self.quit(),
                AppEvent::Start => self.start(),
                AppEvent::Stop => todo!(),
                AppEvent::Pause => todo!(),
                AppEvent::Resume => todo!(),
                AppEvent::Add => self.add_list(),
            },
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit)
            }
            KeyCode::Char('e')=>{self.events.send(AppEvent::Add);}
            KeyCode::Right => self.events.send(AppEvent::Increment),
            KeyCode::Left => self.events.send(AppEvent::Decrement),
            KeyCode::Enter=>self.events.send(AppEvent::Start),
            // Other handlers you could add here.
            _ => {}
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&self) {}

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }
fn start(&mut self, ) ->() {
    // self.add_list();
    let sink =self.sink.as_ref().unwrap();
    let index = Arc::new(AtomicUsize::new(0));

    let list_len = self.list.len();
    let mut count = 0;
	while count < 4 {
		let index_clone = index.clone();
		let i = index.load(Ordering::Relaxed);
		// let txc = tx.clone();
		let source = SineWave::new(self.list[i])
			.take_duration(Duration::from_secs_f32(0.3))
			.amplify(0.20)
			.track_position()
			.periodic_access(Duration::from_millis(100), move |_src| {
				// report progress
				// let t = src.get_pos();
				// txc.send(t).unwrap();
			});

		sink.append(source);
		sink.append(rodio::source::EmptyCallback::new(Box::new(move || {
			// println!("empty callback is now running");
			index_clone
				.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |i| Some((i + 1) % list_len))
				.unwrap();
		})));

		sink.sleep_until_end();
		count += 1;
	}
}
fn add_list(&mut self, ) -> (){
    self.list=vec![440.0, 554.0, 659.0, 784.0]
}

    pub fn increment_counter(&mut self) {
        self.counter = self.counter.saturating_add(1);
    }

    pub fn decrement_counter(&mut self) {
        self.counter = self.counter.saturating_sub(1);
    }
}
