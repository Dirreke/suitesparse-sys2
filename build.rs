use std::{collections::HashSet, env, path::PathBuf, process::Command};

macro_rules! add_if_feature {
    ($s:tt) => {
        #[cfg(feature = $s)]
        $s
    };
}

const ENABLED_LIBRARIES: &[&str] = &[
    add_if_feature!("mongoose"),
    add_if_feature!("amd"),
    add_if_feature!("btf"),
    add_if_feature!("camd"),
    add_if_feature!("ccolamd"),
    add_if_feature!("colamd"),
    add_if_feature!("cholmod"),
    add_if_feature!("cxsparse"),
    add_if_feature!("ldl"),
    add_if_feature!("klu"),
    add_if_feature!("umfpack"),
    add_if_feature!("paru"),
    add_if_feature!("rbio"),
    add_if_feature!("spqr"),
    add_if_feature!("spex"),
    add_if_feature!("graphblas"),
    add_if_feature!("lagraph"),
];

// Ignore some macros (based on https://github.com/rust-lang/rust-bindgen/issues/687#issuecomment-1312298570)
#[derive(Debug)]
struct IgnoreMacros(HashSet<&'static str>);

impl bindgen::callbacks::ParseCallbacks for IgnoreMacros {
    fn will_parse_macro(&self, name: &str) -> bindgen::callbacks::MacroParsingBehavior {
        use bindgen::callbacks::MacroParsingBehavior;
        if self.0.contains(name) {
            MacroParsingBehavior::Ignore
        } else {
            MacroParsingBehavior::Default
        }
    }
}

impl IgnoreMacros {
    const IGNORE_CONSTANTS: [&'static str; 19] = [
        "FE_DIVBYZERO",
        "FE_DOWNWARD",
        "FE_INEXACT",
        "FE_INVALID",
        "FE_OVERFLOW",
        "FE_TONEAREST",
        "FE_TOWARDZERO",
        "FE_UNDERFLOW",
        "FE_UPWARD",
        "FP_INFINITE",
        "FP_INT_DOWNWARD",
        "FP_INT_TONEAREST",
        "FP_INT_TONEARESTFROMZERO",
        "FP_INT_TOWARDZERO",
        "FP_INT_UPWARD",
        "FP_NAN",
        "FP_NORMAL",
        "FP_SUBNORMAL",
        "FP_ZERO",
    ];

    fn new() -> Self {
        Self(Self::IGNORE_CONSTANTS.iter().copied().collect())
    }
}

#[derive(Debug)]
struct Library {
    inc: Option<String>,
    lib: Option<String>,
    is_static: bool,
}

impl Library {
    fn new() -> Self {
        Self {
            inc: Self::find_include_dir(),
            lib: Self::find_lib_dir(),
            is_static: cfg!(feature = "static_libraries"),
        }
    }
    fn find_include_dir() -> Option<String> {
        let include_dir = env::var("SUITESPARSE_INCLUDE_DIR").ok();
        if include_dir.is_some() {
            return include_dir;
        }
        // debian/ubuntu
        for path in &[
            "/usr/include/suitesparse",
            "/usr/local/include/suitesparse",
            "/usr/include",
            "/usr/local/include",
        ] {
            if PathBuf::from(format!("{}/klu.h", path)).exists() {
                return Some(path.to_string());
            }
        }

        // homebrew
        for path in &["/opt/homebrew/Cellar/suite-sparse"] {
            // check if the dir exists
            if !PathBuf::from(path).exists() {
                continue;
            }
            // loop through all directories starting with a version number
            for entry in std::fs::read_dir(path).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let file_name = path.file_name();
                if file_name.is_none() {
                    continue;
                }
                let file_name = file_name.unwrap().to_str().unwrap();
                if !file_name.starts_with(|c: char| c.is_ascii_digit()) {
                    continue;
                }
                for subpath in &["include", "include/suitesparse"] {
                    let path = path.join(subpath);
                    if PathBuf::from(format!("{}/klu.h", path.to_str().unwrap())).exists() {
                        return Some(path.to_str().unwrap().to_string());
                    }
                }
            }
        }
        None
    }
    fn find_lib_dir() -> Option<String> {
        let include_dir = env::var("SUITESPARSE_LIBRARY_DIR").ok();
        if include_dir.is_some() {
            return include_dir;
        }
        let check_ext = if cfg!(feature = "static_libraries") {
            "a"
        } else if cfg!(target_os = "windows") {
            "dll"
        } else if cfg!(target_os = "macos") {
            "dylib"
        } else {
            "so"
        };

        // debian/ubuntu
        for path in &["/usr/lib", "/usr/local/lib", "/usr/lib/x86_64-linux-gnu"] {
            if PathBuf::from(format!("{}/libsuitesparseconfig.{}", path, check_ext)).exists() {
                return Some(path.to_string());
            }
        }

        // homebrew
        for path in &["/opt/homebrew/Cellar/suite-sparse"] {
            // check if the dir exists
            if !PathBuf::from(path).exists() {
                continue;
            }
            // loop through all directories starting with a version number
            for entry in std::fs::read_dir(path).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let file_name = path.file_name();
                if file_name.is_none() {
                    continue;
                }
                let file_name = file_name.unwrap().to_str().unwrap();
                if !file_name.starts_with(|c: char| c.is_ascii_digit()) {
                    continue;
                }
                for subpath in &["lib", "lib64"] {
                    let path = path.join(subpath);
                    if PathBuf::from(format!(
                        "{}/libsuitesparseconfig.{}",
                        path.to_str().unwrap(),
                        check_ext
                    ))
                    .exists()
                    {
                        return Some(path.to_str().unwrap().to_string());
                    }
                }
            }
        }
        None
    }
}

fn build_vendor() -> Result<Library, String> {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    if !manifest.join("vendor/CMakeLists.txt").exists() {
        let status = Command::new("git")
            .current_dir(&manifest)
            .args(["submodule", "update", "--init", "--recursive", "--", "vendor"])
            .status()
            .expect("无法执行 git submodule update");
        assert!(status.success(), "SuiteSparse 子模块初始化失败");
    }

    macro_rules! feature {
        ($s:tt) => {
            if cfg!(feature = $s) {
                "ON"
            } else {
                "OFF"
            }
        };
    }

    let (mut static_libraries, shared_libraries) = if cfg!(feature = "static_libraries") {
        ("ON", "OFF")
    } else {
        ("OFF", "ON")
    };

    if static_libraries == "OFF" && shared_libraries == "OFF" {
        println!("cargo:warning=Both static_libraries and shared_libraries features are disabled. Defaulting to static_libraries.");
        static_libraries = "ON";
    }

    let mut build_libraries = vec!["suitesparse_config"];
    for &lib in ENABLED_LIBRARIES {
        build_libraries.push(lib);
    }

    let mut config = cmake::Config::new("vendor");
    config
        .define("CMAKE_INSTALL_LIBDIR", "lib")
        .define("CMAKE_INSTALL_INCLUDEDIR", "include")
        .define("CMAKE_PROJECT_KLU_INCLUDE", manifest.join("klu-options.cmake"))
        .define("BUILD_STATIC_LIBS", static_libraries)
        .define("BUILD_SHARED_LIBS", shared_libraries)
        .define("SUITESPARSE_ENABLE_PROJECTS", build_libraries.join(";"))
        .define("SUITESPARSE_DEMOS", "OFF")
        .define("SUITESPARSE_CONFIG_USE_OPENMP", feature!("openmp"));

    // KLU 及其排序依赖不调用 BLAS，配置阶段也不要求安装 BLAS。
    if ENABLED_LIBRARIES.iter().all(|library| matches!(*library, "klu" | "amd" | "colamd" | "btf")) {
        config
            .define("SUITESPARSE_REQUIRE_BLAS", "OFF")
            .define("BLA_VENDOR", "Generic")
            .define("KLU_USE_CHOLMOD", "OFF")
            .define("SUITESPARSE_USE_FORTRAN", "OFF");
    }

    let dst = config.build();
    let dst_disp = dst.display();
    let lib_loc = Some(format!("{}/lib", dst_disp));
    let inc_dir = Some(format!("{}/include/suitesparse", dst_disp));
    Ok(Library {
        inc: inc_dir,
        lib: lib_loc,
        is_static: static_libraries == "ON",
    })
}

fn generate_bindings(suitesparse: &Library) -> Result<(), String> {
    let mut lib_args = vec![];
    for &lib in ENABLED_LIBRARIES {
        lib_args.push(format!("-DUSE_{}", lib.to_uppercase()));
    }

    let mut builder = bindgen::Builder::default().header("wrapper.h");
    if let Some(dir) = suitesparse.inc.as_ref() {
        builder = builder.clang_arg(format!("-I{}", dir));
    }

    let bindings = builder
        .clang_args(lib_args)
        .parse_callbacks(Box::new(IgnoreMacros::new()))
        .blocklist_function("klu_(l_)?analyze")
        .blocklist_function("klu_(l_)?(zl_)?(z_)?factor")
        .generate()
        .map_err(|e| e.to_string())?;

    let bindings_rs = PathBuf::from(env::var("OUT_DIR").unwrap()).join("bindings.rs");

    bindings
        .write_to_file(bindings_rs)
        .expect("Couldn't write file bindings.rs!");
    Ok(())
}

fn main() -> Result<(), String> {
    println!("cargo:rerun-if-env-changed=SUITESPARSE_INCLUDE_DIR");
    println!("cargo:rerun-if-env-changed=SUITESPARSE_LIBRARY_DIR");
    // try to find suitesparse
    let mut suitesparse = Library::new();
    if let Some(dir) = suitesparse.inc.as_ref() {
        println!("cargo:suitesparse-include={}", dir);
    }
    if let Some(dir) = suitesparse.lib.as_ref() {
        println!("cargo:suitesparse-lib={}", dir);
    }

    // if we can't find suitesparse or the build_vendor feature is enabled, we build the vendor suitesparse library
    if cfg!(feature = "build_vendor") {
        suitesparse = build_vendor()?;
    }

    // generate bindings to found or build suitesparse
    generate_bindings(&suitesparse)?;

    // let Cargo know about the library files
    if let Some(dir) = suitesparse.lib.as_ref() {
        println!("cargo:rustc-link-search=native={}", dir);
    }

    let mut lib_names = vec!["suitesparseconfig"];
    for &lib in ENABLED_LIBRARIES {
        lib_names.push(lib);
    }

    let library_type = if suitesparse.is_static {
        "static"
    } else {
        "dylib"
    };

    // 静态链接先列使用方，再列其依赖，配置库放在最后。
    if suitesparse.is_static {
        lib_names.reverse();
    }

    // SuiteSparse 在 MSVC 下用 _static 区分静态库和导入库。保留外部库的原有命名兼容性。
    let msvc_static = suitesparse.is_static && env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    for lib_name in &lib_names {
        let suffix = if msvc_static && suitesparse.lib.as_ref().is_some_and(|dir| {
            PathBuf::from(dir).join(format!("{lib_name}_static.lib")).is_file()
        }) {
            "_static"
        } else {
            ""
        };
        println!("cargo:rustc-link-lib={library_type}={lib_name}{suffix}");
    }

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=klu-options.cmake");

    Ok(())
}
