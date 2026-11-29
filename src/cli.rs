use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
	name = "zwload",
	version,
	about = "CLI HTTP LOAD TESTER WITH LIVE TUI (for your own server)"
)]
pub struct Args {
	///target url ( examples : http://127.0.0.1:8000(
	pub url: String,

	///concurrent workers
	#[arg(short = 'c', long, default_value_t = 10)]
	pub concurrency: usize,

	///tempoh ujian dalam saat
	#[arg(short = 'd', long, default_value_t = 10)]
	pub duration: u64,
}
