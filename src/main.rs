// Define the Data Structures and Imports
use anyhow::{Context, Result};
use clap::Parser;
use serde::Deserialize;
use std::path::PathBuf;

//A simple CLI quiz game converted to Rust.

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]

struct Args {
    //Path to the CSV file containing questions and answers.
    #[arg(short, long, default_value = "../problem.csv")]
    csv: PathBuf,
}
// Represents a single quiz question and its correct answer.
#[derive(Debug, Deserialize)]
struct Problem {
    question: String,
    answer: String,
}
