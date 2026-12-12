//Creator -> Th!rtexe [github/Telegram: @Thirtexe, email: Thirtexe@gmail.com]
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use regex::Regex;
use std::time::Instant;
use serde::Serialize;
use std::process::exit;
use std::sync::LazyLock;
use clap::Parser;
//Regex
static GAT_CALL: LazyLock<Regex> = LazyLock::new(||  {
    Regex::new(r"^\s*([a-z_]+)([(][a-z0-9,_()\-\s]*[)])\s*(u?)(?:\\.*)*$").unwrap()
});
static VA_C: LazyLock<Regex> = LazyLock::new(||  {
    Regex::new(r"^va\s+([a-z_]+)\s*:\s*([a-z0-9()_,\-\s]+)\s*(u?)(?:\\.*)*$").unwrap()
});
static C_GAT: LazyLock<Regex> = LazyLock::new(||  {
    Regex::new(r"^gat\s+([a-z_]*)([(][_a-z,\s]*[)])\s*:\s*([a-z_0-9(),\-\s]+)\s*(u?)(?:\\.*)*$").unwrap()
});
static ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[a-z_][a-z0-9_]*").unwrap());
static CH_VA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([a-z_]+)\s*:\s*([a-z0-9()_,\-\s]+)\s*(u?)(?:\\.*)*$").unwrap()
});
//Structs
#[derive(Clone)]
struct Gate {
    pars: Vec<String>,
    content: String,
}

#[derive(Parser, Debug)]
#[command(author, version, about = "Rose Engine", long_about = None)]
struct Args {
    #[arg(value_name = "FILE")]
    file: String,
    #[arg(long, default_value_t = false)]
    json: bool,
}

#[derive(Serialize)]
struct EngineResult {
    success: bool,
    output: Vec<i16>,
    error: Option<String>,
    time: f64,
}

struct Engine {
    va_dic: HashMap<String, String>,
    gat_dic: HashMap<String, Gate>,
    gat_names: Vec<&'static str>,
    output: Vec<i16>,
    deep: i16,
}
//impl
impl Engine {
    fn new() -> Self {
        Self {
        va_dic: HashMap::new(),
        gat_dic: HashMap::new(),
        gat_names: vec!["and", "or", "not", "nand", "nor", "xor", "xnor", "log"],
        output: Vec::new(),
        deep: 0,
        }
    }
    fn check_deep(&mut self) -> Result<(), String> {
        self.deep += 1;
        if self.deep > 200 {
            return Err("Code gets too deep -> a gate can't call itself (directly or through other gates)".to_string())
        }
        Ok(())
    }
    fn eval_arg(&mut self, arg: &str) -> Result<String, String> {
        self.check_deep()?;
        let res = self.eval_inner(arg);
        self.deep -= 1;
        res
    }
    fn eval_inner(&mut self, arg: &str) -> Result<String, String> {
        if let Ok(n) = arg.parse::<i16>() {
            if n.is_negative() {
                return Err("You can't use negative numbers -> only use 1 and 0".to_string())
            }
            return Ok(arg.to_string());
        }
        if let Some(v) = self.va_dic.get(arg) {
            return Ok(v.clone());
        }
        let name = arg.split('(').next().unwrap_or("").trim();
        if self.gat_names.contains(&name) {
            return self.content_runner(arg);
        }
        if self.gat_dic.contains_key(name) {
            return self.gate_runner(arg);
        }
        Err(format!("Unknown name: {}", arg))
    }
    fn gate_runner(&mut self, line: &str) -> Result<String, String> {
        let line = line.trim().to_string();
        let result: Result<String, String>;
        if let Some(r) = GAT_CALL.captures(&line) {
            if r.get(1).is_none() {
                return Err("Invalid Gate name".to_string());
            } else if r.get(2).is_none() {
                return Err("Invalid Gate parameter".to_string());
            } else {
                let gat_name = r[1].trim().to_string();
                if !self.gat_dic.contains_key(&gat_name) {
                    return Err(format!("Unknown gate: {} -> use a built-in gate or a gate you created", gat_name))
                }
                let gate = self.gat_dic[&gat_name].clone();
                let args = r[2].trim().strip_prefix('(').and_then(|c| c.strip_suffix(')')).unwrap_or("").to_string();
                let args_list: Vec<String> = get_content(&args);
                if gate.pars.len() != args_list.len() {
                    return Err(format!("'{}' needs {} argument(s), got {} -> give '{0}' {1} argument(s)", gat_name, gate.pars.len(), args_list.len()));
                }
                let mut pars: Vec<String> = Vec::new();
                let mut value: String; 
                for arg in args_list {
                    value = self.eval_arg(&arg)?;
                    pars.push(value);
                };
                let replaced = parameter_replacer(&gate.content, &gate.pars, &pars);
                result = self.eval_arg(&replaced);
            };
        } else {
            return Err("Unknown gate call syntax -> use 'gate_name([arguments])'".to_string())
        };
        result
    }
    fn content_runner(&mut self, line: &str) -> Result<String, String> {
        let mut line: String = line.to_string();
        let mut gate_res: i16 = 0;
        line = line.to_lowercase().trim().to_string();
        if line.parse::<i16>().is_ok() {
            return Ok(line)
        }
        if let Some(v) = self.va_dic.get(&line) {
            return Ok(v.clone())
        }
        if let Some(r) = GAT_CALL.captures(&line) {
            if r.get(1).is_none() {
                return Err("Invalid Gate name".to_string());
            } else if r.get(2).is_none() {
                return Err("Invalid Gate parameter".to_string());
            } else {
                let gate_name = r[1].trim().to_string();
                let content = r[2].trim().strip_prefix('(').and_then(|c| c.strip_suffix(')')).unwrap_or("").to_string();
                let args: Vec<String> = get_content(&content);
                let mut value: String;
                let mut pars: Vec<String> = vec![];
                for arg in args {
                    value = self.eval_arg(&arg)?;
                    pars.push(value.to_string());
                };
                let needed = match gate_name.as_str() {
                    "not" | "log" => 1,
                    _ => 2,
                };
                if pars.len() != needed {
                    return Err(format!("'{}' needs {} argument(s), got {} -> give '{0}' {1} argument(s)", gate_name, needed, pars.len()));
                }
                if gate_name == "and" {
                    gate_res = and(pars[0].parse().unwrap(), pars[1].parse().unwrap());
                } else if gate_name == "or" {
                    gate_res = or(pars[0].parse().unwrap(), pars[1].parse().unwrap());
                } else if gate_name == "not" {
                    gate_res = not(pars[0].parse().unwrap());
                } else if gate_name == "nand" {
                    gate_res = nand(pars[0].parse().unwrap(), pars[1].parse().unwrap());
                } else if gate_name == "nor" {
                    gate_res = nor(pars[0].parse().unwrap(), pars[1].parse().unwrap());
                } else if gate_name == "xor" {
                    gate_res = xor(pars[0].parse().unwrap(), pars[1].parse().unwrap());
                } else if gate_name == "xnor" {
                    gate_res = xnor(pars[0].parse().unwrap(), pars[1].parse().unwrap());
                } else if gate_name == "log" {
                    gate_res = self.log(pars[0].parse().unwrap());
                };
            };
        } else {
            return Err("Unknown gate call syntax -> use 'gate_name([arguments])'".to_string())
        };
        Ok(gate_res.to_string())
    }
    fn create_va(&mut self, line: &str) -> Result<(), String> {
        let mut line: String = line.to_string();
        line = line.to_lowercase().trim().to_string();
        if let Some(result) = VA_C.captures(&line) {
            if result.get(1).is_none() {
                return Err("Invalid Variable name -> use 'a-z _' characters".to_string());
            } else if result.get(2).is_none() {
                return Err("Invalid Variable value -> use number, a gate call or a variable as the value".to_string());
            } else {
                let va_name = result[1].trim().to_string();
                if self.gat_dic.contains_key(&va_name) || self.gat_names.contains(&va_name.as_str()) {
                    return Err(format!("You can't create va named '{}' (reserved) -> use another name", va_name))
                }
                if self.va_dic.contains_key(&va_name) {
                    return Err(format!("Variable '{}' already exists -> use another name", va_name))
                }
                if va_name == "va" || va_name == "gat" {
                    return Err(format!("You can't use the keywords for va name -> use another name"))
                }
                let va_raw_content = result[2].trim().to_string();
                let va_content = self.eval_arg(&va_raw_content)?;
                self.va_dic.insert(va_name, va_content);
            };
        } else {
            return Err("Unknown va creation syntax -> use 'va va_name: value'".to_string())
        };
        Ok(())
    }
    fn create_gat(&mut self, line: &str) -> Result<(), String> {
        let mut line: String = line.to_string();
        line = line.to_lowercase().trim().to_string();
        if let Some(r) = C_GAT.captures(&line) {
            if r.get(1).is_none() {
                return Err("Invalid Gate name".to_string());
            } else if r.get(2).is_none() {
                return Err("Invalid Gate parameter".to_string());
            } else if r.get(3).is_none() {
                return Err("Invalid Gate content".to_string());
            } else {
                let gat_name = r[1].trim().to_string();
                if self.gat_dic.contains_key(&gat_name) || self.gat_names.contains(&gat_name.as_str()) {
                    return Err(format!("You can't recreate the '{}' gate -> use another name", gat_name))
                } 
                if gat_name == "va" || gat_name == "gat" {
                    return Err(format!("You can't use the keywords for gate name -> use another name"))
                }
                let gate_pars_str = r[2].trim().strip_prefix('(').and_then(|c| c.strip_suffix(')')).unwrap_or("").to_string();
                let gate_content = r[3].trim().to_string();
                let gate_pars: Vec<String> = get_content(&gate_pars_str);
                let mut unique_pars: HashSet<&str> = std::collections::HashSet::new();
                for par in &gate_pars {
                    if self.gat_names.contains(&par.as_str()) || self.gat_dic.contains_key(par) {
                        return Err(format!("'{}' can't have parameter named '{}' (reserved) -> use another name", gat_name, par))
                    }
                    if !unique_pars.insert(par) {
                        return Err(format!("You can't define '{}' twice -> don't use similar names", par))
                    }
                }
                let new_gate: Gate = Gate { pars: gate_pars, content: gate_content };
                self.gat_dic.insert(r[1].trim().to_string(), new_gate);
            };
        } else {
            return Err("Invalid Gate creation -> use 'gat gate_name([parameters]): gate/value'".to_string());
        };
        Ok(())
    }
    fn check(&mut self, line: &str) -> Result<(), String> {
        let line = line.to_lowercase().trim().to_string();
        if line.starts_with("gat ") {
            self.create_gat(&line)
        } else if line.starts_with("va ") {
            self.create_va(&line)
        } else if let Some(cv) = CH_VA.captures(&line) {
            if cv.get(1).is_none() {
                return Err("Invalid Va name".to_string());
            } else if cv.get(2).is_none() {
                return Err("Invalid Va value".to_string());
            } else {
                let va_name = cv[1].trim();
                let mut help_text = format!("Create '{}' first", va_name);
                if va_name == "va" || va_name == "gat" {
                    help_text = "use another name".to_string();
                }
                if self.gat_dic.contains_key(va_name) || self.gat_names.contains(&va_name) {
                    return Err(format!("You can't use va named '{}' (reserved) -> use another name", va_name))
                }
                let va_raw_content = cv[2].trim();
                if !self.va_dic.contains_key(va_name) {
                    return Err(format!("Invalid va value changing -> {}", help_text))
                } else {
                    let va_content = self.eval_arg(&va_raw_content)?;
                    self.va_dic.insert(va_name.to_string(), va_content);
                }
                Ok(())
            }
        } else {
            self.eval_arg(&line)?;
            Ok(())
        }
    }
    fn log(&mut self, mut a: i16) -> i16 {
        if a > 1 {
            a = 1;
        }
        self.output.push(a);
        1
    }
    fn get_data(&self) -> &Self {
        self
    }
}
//gates
fn and(mut a: i16, mut b: i16) -> i16 {
    if a > 1 {
        a = 1;
    }
    if b > 1 {
        b = 1;
    }
    if a == 1 && b == 1 {
        1
    } else {
        0
    }
}

fn or(mut a: i16, mut b: i16) -> i16 {
    if a > 1 {
        a = 1;
    }
    if b > 1 {
        b = 1;
    }
    if a == 1 || b == 1 {
        1
    } else {
        0
    }
}

fn not(mut a: i16) -> i16 {
    if a > 1 {
        a = 1;
    }
    if a == 0 {
        1
    } else {
        0
    }
}

fn nand(mut a: i16, mut b: i16) -> i16 {
    if a > 1 {
        a = 1;
    }
    if b > 1 {
        b = 1;
    }
    if a == 1 && b == 1 {
        0
    } else {
        1
    }
}

fn nor(mut a: i16, mut b: i16) -> i16 {
    if a > 1 {
        a = 1;
    }
    if b > 1 {
        b = 1;
    }
    if a == 0 && b == 0 {
        1
    } else {
        0
    }
}

fn xor(mut a: i16, mut b: i16) -> i16 {
    if a > 1 {
        a = 1;
    }
    if b > 1 {
        b = 1;
    }
    if a != b {
        1
    } else {
        0
    }
}

fn xnor(mut a: i16, mut b: i16) -> i16 {
    if a > 1 {
        a = 1;
    }
    if b > 1 {
        b = 1;
    }
    if a == b {
        1
    } else {
        0
    }
}

fn get_content(content: &str) -> Vec<String> {
    let content: String = content.to_lowercase().trim().to_string();
    let mut word: String = String::from("");
    let mut deep: i8 = 0;
    let mut args: Vec<String> = vec![];
    for ch in content.chars() {
        if ch == '(' {
            word.push(ch);
            deep += 1;
        } else if ch == ')' {
            word.push(ch);
            deep -= 1;
        } else if ch == ',' && deep == 0 {
            args.push(word.trim().to_string());
            word.clear();
        } else {
            word.push(ch);
        }
    }
    if !word.is_empty() {
        args.push(word.trim().to_string());
    }
    args
}

fn parameter_replacer(content: &str, names: &[String], values: &[String]) -> String {
    ID.replace_all(content, |c: &regex::Captures| {
        match names.iter().position(|n| n == &c[0]) {
            Some(i) => values[i].clone(),
            None => c[0].to_string(),
        }
    }).into_owned()
}

fn end(data: &Engine, success: bool, time: f64, r_err: Option<String>, l: &str, json: &bool) {
    let err = r_err.map(|e| format!("{} [{}]", e, l));
    if *json {
        let data_res: EngineResult = EngineResult { 
            success,
            output: data.output.clone(),
            error: err,
            time,
        };
        let json_output = serde_json::to_string_pretty(&data_res).unwrap();
        println!("{}", json_output);
    } else {
        if success {
            println!("output:\n{:?}", data.output.clone());
        } else {
            println!("ERR -> {:?}", Some(err));
        }
    }
    let exit_code = if success { 0 } else { 1 };
    exit(exit_code);
}  

fn main() {
    let args = Args::parse();
    let mut engine = Engine::new();
    let input: String = args.file;
    let json = args.json;
    let ext_ok = Path::new(&input)
    .extension()
    .and_then(|e| e.to_str())
    .map(|e| matches!(e.to_lowercase().as_str(), "roz" | "txt"))
    .unwrap_or(false);
    if !ext_ok {
        println!("Invalid file type -> use a '.roz' or '.txt' file");
        return;
    }
    if !input.is_empty() {
        if Path::new(&input).is_file() {
            let content = fs::read_to_string(&input).expect("File read error");
            let lines: Vec<&str> = content.lines().collect();
            let mut finl_error: Option<String> = None;
            let start_time = Instant::now();
            let mut l = 0;
            for line in lines {
                l += 1;
                if line.trim().to_string().starts_with("\\") || line.trim().is_empty() {
                    continue;
                } else {
                    let result = engine.check(&line);
                    if let Err(err) = result {
                        finl_error = Some(err);
                        break;
                    }
                }
            }
            let duration = start_time.elapsed();
            let ms: f64 = (duration.as_secs_f64() * 1000.0).round() / 1000.0;
            end(engine.get_data(), finl_error.is_none(), ms, finl_error, &l.to_string(), &json);
        } else {
            println!("File doesn't exist -> create it first");
        }
    } else {
        println!("Empty line error");
    }
}
