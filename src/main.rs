fn get_os() -> &'static str { return std::env::consts::OS; }

pub fn main() -> std::io::Result<()> {
  // Load the libnode dynamic library
  let nodejs_lib = match get_os() {
    "windows" => "libnode.dll",
    "macos" => "libnode.dylib",
    "linux" => "libnode.so",
    _ => "libnode.so"
  };

  println!("trying to load {nodejs_lib}");

  let nodejs = edon::Nodejs::load_default(nodejs_lib)?;

  // Execute JavaScript with
  nodejs.eval_blocking(r#"
    const message = "Hello World";
    console.log(message);
  "#)?;

  // Execute TypeScript with
  nodejs.eval_typescript_blocking(r#"
    const message: string = "Hello World TypeScript";
    console.log(message);
  "#)?;

  // Execute n-api code with
  nodejs.exec(|env| {
    let mut global_this = env.get_global()?;

    let key = env.create_string("meaningOfLife")?;
    let value = env.create_uint32(42)?;

    global_this.set_property(key, value)?;
    Ok(())
  })?;

  nodejs.eval("console.log(globalThis.meaningOfLife)", |_, _|{})?;

  Ok(())
}
