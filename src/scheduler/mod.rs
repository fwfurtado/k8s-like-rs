pub trait Scheduler {
    fn select_candidate_nodes(&self) -> Vec<String>;
    fn score(&self) -> f64;
    fn pick_best_node(&self) -> String;
}