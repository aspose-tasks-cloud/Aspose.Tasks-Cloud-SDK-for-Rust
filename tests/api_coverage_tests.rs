/*
* MIT License

* Copyright (c) 2026 Aspose Pty Ltd

* Permission is hereby granted, free of charge, to any person obtaining a copy
* of this software and associated documentation files (the "Software"), to deal
* in the Software without restriction, including without limitation the rights
* to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
* copies of the Software, and to permit persons to whom the Software is
* furnished to do so, subject to the following conditions:

* The above copyright notice and this permission notice shall be included in all
* copies or substantial portions of the Software.

* THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
* IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
* FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
* AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
* LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
* OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
* SOFTWARE.
*/

//! Verifies that every TasksApi method is used by at least one test.

use std::fs;
use std::path::Path;

#[test]
fn each_api_method_should_be_covered_with_at_least_one_test() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let api_source =
        fs::read_to_string(manifest_dir.join("src/api.rs")).expect("cannot read src/api.rs");

    let mut methods = Vec::new();
    for line in api_source.lines() {
        let line = line.trim_start();
        if let Some(rest) = line.strip_prefix("pub async fn ") {
            if let Some(name) = rest.split('(').next() {
                methods.push(name.to_string());
            }
        }
    }
    assert!(!methods.is_empty(), "no api methods found in src/api.rs");

    let mut tests_content = String::new();
    let mut dirs = vec![manifest_dir.join("tests")];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).expect("cannot read tests dir") {
            let path = entry.expect("cannot read dir entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                tests_content.push_str(&fs::read_to_string(&path).expect("cannot read test file"));
            }
        }
    }

    let uncovered: Vec<String> = methods
        .into_iter()
        .filter(|method| !tests_content.contains(&format!(".{}(", method)))
        .collect();

    assert!(
        uncovered.is_empty(),
        "usage of api methods not found in tests: {}",
        uncovered.join(", ")
    );
}
