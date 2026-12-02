// cub: entry. Parse plan, dispatch actions, exit. No business logic.
// cub: entry. Parse plan, dispatch actions, exit. No business logic.
mod proto;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: baker <path_to_plan.json>");
        std::process::exit(1);
    }

    let plan_path = &args[1];
    let file_content = fs::read_to_string(plan_path).expect("Failed to read plan file");
    
    let plan: proto::Plan = serde_json::from_str(&file_content).expect("Failed to parse JSON");

    println!("--- TRACEBAKER PAYLOAD ---");
    println!("AI Reasoning: {}", plan.reasoning);
    println!("Estimated Time: {} ms", plan.estimated_ms);
    println!("Actions to execute: {:?}", plan.actions);
    println!("Actions skipped: {:?}", plan.skip);
    // Later, we will loop through plan.actions and call the actions module here
    println!("Success. Exiting.");
}