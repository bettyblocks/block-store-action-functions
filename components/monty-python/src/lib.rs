mod runner;

wit_bindgen::generate!({ world: "monty-python", path: "wit" });

use exports::betty::monty_python::sandbox::{Guest, Output};

struct Component;

impl Guest for Component {
    fn run(code: String) -> Result<Output, String> {
        runner::run(&code).map(|r| Output {
            value: r.value,
            stdout: r.stdout,
        })
    }
}

export!(Component);
