use rand::Rng;
use tracing::warn;

pub struct DBusFuzzer;

impl DBusFuzzer {
    pub fn fuzz_message(original: Vec<u8>) -> Vec<u8> {
        let mut fuzzed = original.clone();
        let mut rng = rand::thread_rng();
        
        // Randomly flip some bytes
        if !fuzzed.is_empty() && rng.gen_bool(0.1) {
            let idx = rng.gen_range(0..fuzzed.len());
            fuzzed[idx] = rng.r#gen();
            warn!(event = "fuzz_action", index = idx, message = "🧪 Fuzzer mutated D-Bus message byte");
        }
        
        fuzzed
    }
}
