use ratatui::crossterm::event::{self, Event as CrosstermEvent, KeyCode, KeyEventKind};
use rodio::Decoder;
use rodio::OutputStream;
use rodio::OutputStreamBuilder;
use rodio::Sink;
use rodio::Source;
use rodio::source::SineWave;
use std::fs;
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::sync::mpsc;

use std::thread;
use std::time::Duration;
fn main() -> io::Result<()> {
    println!("Press Enter to start");
    let dir = Path::new("C:\\Users\\Admin\\Music\\YOASOBI");
    // let playlist = vec![440.0, 554.0, 659.0, 784.0];
    let playlist = walk_dir(dir)?;
    let mut app = Player::new();
    app.list = Some(playlist);
    app.index = Some(0);
    app.run();
    Ok(())
}
fn walk_dir(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut list = vec![];
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().unwrap() == "flac" {
                list.push(path);
            }
        }
    }
    Ok(list)
}

struct Player {
    running: bool,
    sink: Sink,
    list: Option<Vec<PathBuf>>,
    index: Option<usize>,
    events: EventHandler,
    _stream_handle: OutputStream,
}

impl Player {
    fn all(&self) {
        if let Some(list) = self.list.as_deref() {
            for path in list {
                let sender = self.events.sender.clone();

                let file = File::open(path).unwrap();
                // Decode that sound file into a source
                let source = Decoder::try_from(file)
                    .unwrap()
                    // .take_duration(Duration::from_secs(5))
                    .track_position()
                    .periodic_access(Duration::from_millis(100), move |src| {
                        // 首次迭代时以及周期执行的闭包
                        let dur = src.get_pos();
                        sender.send(PlayerEvent::Report(Report::Pos(dur))).unwrap();
                    });
                self.sink.append(source);
            }
        }
    }
    fn new() -> Self {
        let _stream_handle = OutputStreamBuilder::open_default_stream().unwrap();
        let sink = rodio::Sink::connect_new(_stream_handle.mixer());
        Self {
            running: true,
            sink,
            list: None,
            index: None,
            events: EventHandler::new(),
            _stream_handle,
        }
    }
    fn run(mut self) {
        while self.running {
            self.handle_events();
        }
    }
    fn handle_events(&mut self) -> () {
        match self.events.next() {
            PlayerEvent::TermEvent(event) => match event {
                CrosstermEvent::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    self.handle_key_event(key_event)
                }
                _ => {}
            },
            PlayerEvent::Op(op) => match op {
                OpEvent::Start => {
                    if !self.sink.empty() {
                        return;
                    }
                    self.all();
                }
                OpEvent::Stop => self.sink.stop(),
                OpEvent::Switch => {
                    let sink = &self.sink;
                    if sink.is_paused() {
                        sink.play();
                    } else {
                        sink.pause()
                    }
                }
                OpEvent::Quit => {
                    self.running = false;
                }
            },
            PlayerEvent::Report(report) => match report {
                Report::Empty => {
                    self.index = self.index.and_then(|mut i| {
                        let len = self.list.clone().unwrap().len();
                        i = (i + 1) % len;
                        Some(i)
                    });
                    self.events.send(OpEvent::Start);
                }
                Report::Pos(dur) => {
                    let stdout = std::io::stdout();
                    let mut output = stdout.lock();
                    let _ = write!(output, "\r{:?} ", dur);
                    output.flush().unwrap();
                }
                Report::Idx(i) => {
                    println!("\nindex: {} ", i)
                }
            },
        }
    }

    fn start(&mut self) {
        let index = self.index.unwrap();
        let path = &self.list.as_ref().unwrap()[index];
        let sender = self.events.sender.clone();
        let sender2 = self.events.sender.clone();
        let source = {
            let file = File::open(path).unwrap();
            // Decode that sound file into a source
            let source = Decoder::try_from(file).unwrap();
            source
                .take_duration(Duration::from_secs(5))
                .track_position()
                .periodic_access(Duration::from_millis(100), move |src| {
                    // 首次迭代时以及周期执行的闭包
                    let dur = src.get_pos();
                    sender.send(PlayerEvent::Report(Report::Pos(dur))).unwrap();
                })
        };
        let call_back = rodio::source::EmptyCallback::new(Box::new(move || {
            sender2.send(PlayerEvent::Report(Report::Empty)).unwrap();
        }));
        self.events
            .sender
            .send(PlayerEvent::Report(Report::Idx(index)))
            .unwrap();
        self.sink.append(source);
        self.sink.append(call_back);
        self.sink.play();
    }

    fn handle_key_event(&self, key_event: event::KeyEvent) {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => self.events.send(OpEvent::Quit),
            KeyCode::Enter => self.events.send(OpEvent::Start),
            KeyCode::Char(' ') => self.events.send(OpEvent::Switch),
            KeyCode::Char('d') => self.events.send(OpEvent::Stop),
            _ => todo!(),
        }
    }
}

fn _sine_wave(freq: f32, sender: mpsc::Sender<PlayerEvent>) -> impl Source {
    let source = SineWave::new(freq)
        .take_duration(Duration::from_secs_f32(0.5))
        .amplify(0.20)
        .track_position()
        .periodic_access(Duration::from_millis(100), move |src| {
            // 首次迭代时以及周期执行的闭包
            let dur = src.get_pos();
            sender.send(PlayerEvent::Report(Report::Pos(dur))).unwrap();
        });
    source
}
#[derive(Debug)]
enum Report {
    Pos(Duration),
    Empty,
    Idx(usize),
}
enum OpEvent {
    Start,
    Switch,
    Stop,
    Quit,
}
#[derive(Debug)]
struct EventHandler {
    sender: mpsc::Sender<PlayerEvent>,

    receiver: mpsc::Receiver<PlayerEvent>,
}

impl EventHandler {
    fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        let actor = EventThread::new(sender.clone());
        thread::spawn(|| actor.run());
        Self { sender, receiver }
    }
    fn next(&self) -> PlayerEvent {
        self.receiver.recv().unwrap()
    }
    fn send(&self, op: OpEvent) {
        let _ = self.sender.send(PlayerEvent::Op(op));
    }
}

enum PlayerEvent {
    TermEvent(CrosstermEvent),
    Op(OpEvent),
    Report(Report),
}
struct EventThread {
    sender: mpsc::Sender<PlayerEvent>,
}

impl EventThread {
    fn new(sender: mpsc::Sender<PlayerEvent>) -> Self {
        Self { sender }
    }

    fn run(self) {
        loop {
            if event::poll(Duration::from_millis(100)).unwrap() {
                let event = event::read().unwrap();
                self.send(PlayerEvent::TermEvent(event));
            }
        }
    }

    fn send(&self, event: PlayerEvent) {
        let _ = self.sender.send(event);
    }
}
