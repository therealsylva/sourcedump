use std::collections::HashMap;

pub fn detect_language(extension: &str) -> Option<String> {
    let lang_map = get_language_map();
    lang_map.get(extension).cloned()
}

fn get_language_map() -> HashMap<&'static str, String> {
    let mut map = HashMap::new();
    
    // Programming languages
    map.insert("rs", "Rust".to_string());
    map.insert("py", "Python".to_string());
    map.insert("js", "JavaScript".to_string());
    map.insert("jsx", "JavaScript".to_string());
    map.insert("ts", "TypeScript".to_string());
    map.insert("tsx", "TypeScript".to_string());
    map.insert("go", "Go".to_string());
    map.insert("java", "Java".to_string());
    map.insert("c", "C".to_string());
    map.insert("h", "C".to_string());
    map.insert("cpp", "C++".to_string());
    map.insert("cxx", "C++".to_string());
    map.insert("cc", "C++".to_string());
    map.insert("hpp", "C++".to_string());
    map.insert("cs", "C#".to_string());
    map.insert("php", "PHP".to_string());
    map.insert("rb", "Ruby".to_string());
    map.insert("swift", "Swift".to_string());
    map.insert("kt", "Kotlin".to_string());
    map.insert("scala", "Scala".to_string());
    map.insert("r", "R".to_string());
    map.insert("m", "Objective-C".to_string());
    map.insert("pl", "Perl".to_string());
    map.insert("pm", "Perl".to_string());
    map.insert("sh", "Shell".to_string());
    map.insert("bash", "Shell".to_string());
    map.insert("zsh", "Shell".to_string());
    map.insert("fish", "Shell".to_string());
    map.insert("ps1", "PowerShell".to_string());
    map.insert("bat", "Batch".to_string());
    map.insert("cmd", "Batch".to_string());
    map.insert("sql", "SQL".to_string());
    map.insert("lua", "Lua".to_string());
    map.insert("vim", "Vim Script".to_string());
    map.insert("el", "Emacs Lisp".to_string());
    map.insert("lisp", "Lisp".to_string());
    map.insert("hs", "Haskell".to_string());
    map.insert("ml", "OCaml".to_string());
    map.insert("fs", "F#".to_string());
    map.insert("dart", "Dart".to_string());
    map.insert("nim", "Nim".to_string());
    map.insert("zig", "Zig".to_string());
    map.insert("cr", "Crystal".to_string());
    map.insert("ex", "Elixir".to_string());
    map.insert("exs", "Elixir".to_string());
    map.insert("erl", "Erlang".to_string());
    map.insert("hrl", "Erlang".to_string());
    map.insert("elm", "Elm".to_string());
    map.insert("purs", "PureScript".to_string());
    map.insert("idr", "Idris".to_string());
    map.insert("lds", "Idris".to_string());
    map.insert("clj", "Clojure".to_string());
    map.insert("cljs", "ClojureScript".to_string());
    map.insert("cljc", "Clojure".to_string());
    map.insert("edn", "Clojure".to_string());
    map.insert("coffee", "CoffeeScript".to_string());
    map.insert("litcoffee", "CoffeeScript".to_string());
    map.insert("tsv", "CoffeeScript".to_string());
    map.insert("groovy", "Groovy".to_string());
    map.insert("gradle", "Groovy".to_string());
    map.insert("gvy", "Groovy".to_string());
    map.insert("gy", "Groovy".to_string());
    map.insert("gsh", "Groovy".to_string());
    
    // Web technologies
    map.insert("html", "HTML".to_string());
    map.insert("htm", "HTML".to_string());
    map.insert("css", "CSS".to_string());
    map.insert("scss", "SCSS".to_string());
    map.insert("sass", "Sass".to_string());
    map.insert("less", "Less".to_string());
    map.insert("styl", "Stylus".to_string());
    map.insert("vue", "Vue".to_string());
    map.insert("svelte", "Svelte".to_string());
    
    // Configuration and data formats
    map.insert("json", "JSON".to_string());
    map.insert("xml", "XML".to_string());
    map.insert("yaml", "YAML".to_string());
    map.insert("yml", "YAML".to_string());
    map.insert("toml", "TOML".to_string());
    map.insert("ini", "INI".to_string());
    map.insert("cfg", "INI".to_string());
    map.insert("conf", "INI".to_string());
    map.insert("properties", "Properties".to_string());
    map.insert("env", "Environment".to_string());
    
    // Documentation
    map.insert("md", "Markdown".to_string());
    map.insert("markdown", "Markdown".to_string());
    map.insert("rst", "reStructuredText".to_string());
    map.insert("tex", "TeX".to_string());
    map.insert("latex", "LaTeX".to_string());
    map.insert("bib", "BibTeX".to_string());
    map.insert("adoc", "AsciiDoc".to_string());
    map.insert("asciidoc", "AsciiDoc".to_string());
    map.insert("txt", "Plain Text".to_string());
    map.insert("text", "Plain Text".to_string());
    
    // Build and project files
    map.insert("makefile", "Makefile".to_string());
    map.insert("cmake", "CMake".to_string());
    map.insert("dockerfile", "Dockerfile".to_string());
    map.insert("docker-compose", "Docker Compose".to_string());
    map.insert("babelrc", "Babel".to_string());
    map.insert("eslintrc", "ESLint".to_string());
    map.insert("prettierrc", "Prettier".to_string());
    map.insert("tsconfig", "TypeScript Config".to_string());
    map.insert("package", "NPM Package".to_string());
    map.insert("lock", "Lock File".to_string());
    map.insert("gemfile", "Ruby Gemfile".to_string());
    map.insert("podfile", "CocoaPods".to_string());
    map.insert("cartfile", "Carthage".to_string());
    map.insert("build", "Build File".to_string());
    map.insert("gradle", "Gradle".to_string());
    map.insert("pom", "Maven".to_string());
    
    map
}