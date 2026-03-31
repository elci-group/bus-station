use wasmer::{Instance, Module, Store, Value, imports};
use tracing::info;

pub struct WasmMiddleware {
    store: Store,
    module: Module,
}

impl WasmMiddleware {
    pub fn new(wasm_bytes: &[u8]) -> anyhow::Result<Self> {
        let store = Store::default();
        let module = Module::new(&store, wasm_bytes)?;
        Ok(Self { store, module })
    }

    pub fn execute_rule(&mut self, input: i32) -> anyhow::Result<i32> {
        let import_object = imports! {};
        let instance = Instance::new(&mut self.store, &self.module, &import_object)?;
        let run_rule = instance.exports.get_function("run_rule")?;
        let result = run_rule.call(&mut self.store, &[Value::I32(input)])?;
        
        info!(event = "wasm_exec", input = input, result = ?result[0]);
        Ok(match result[0] {
            Value::I32(v) => v,
            _ => 0,
        })
    }
}
