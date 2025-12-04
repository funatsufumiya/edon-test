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

  println!("(output below is ClojureScript interop)");

  nodejs.eval_blocking(r#"
  if(typeof Math.imul == "undefined" || (Math.imul(0xffffffff,5) == 0)) {
      Math.imul = function (a, b) {
          var ah  = (a >>> 16) & 0xffff;
          var al = a & 0xffff;
          var bh  = (b >>> 16) & 0xffff;
          var bl = b & 0xffff;
          // the shift by 0 fixes the sign on the high part
          // the final |0 converts the unsigned value into a signed value
          return ((al * bl) + (((ah * bl + al * bh) << 16) >>> 0)|0);
      }
  }

  var path = require("path");
  try {
      require("source-map-support").install();
  } catch(err) {
  }
  require(path.join(path.resolve("."),"cljs-test","out","goog","bootstrap","nodejs.js"));
  require(path.join(path.resolve("."),"cljs-test","out","cljs_deps.js"));
  goog.global.CLOSURE_UNCOMPILED_DEFINES = {"cljs.core._STAR_target_STAR_":"nodejs"};
  goog.require("cljs_test.core");
  goog.require("cljs.nodejscli");
  "#)?;


  Ok(())
}
