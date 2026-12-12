pub fn add_command(history: &mut std::collections::VecDeque<String>, command: String, k: usize) {
    history.push_back(command);
    while history.len() > k {
        let _ = history.pop_front();
    }
}
