use std::path::Path;
use std::process::{Command, Output};

/// Runs the tool with a config and a data folder of its own, away from the user's.
fn cli_env(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_copal-cli"))
        .env("COPAL_CONFIG_DIR", dir.join("config"))
        .env("COPAL_DATA_DIR", dir.join("data"))
        .args(args)
        .output()
        .unwrap()
}

fn ok_env(dir: &Path, args: &[&str]) -> String {
    let out = cli_env(dir, args);
    assert!(
        out.status.success(),
        "{args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// Copal ships no printers: tests that need one put it in the config folder of the test.
fn test_printer(d: &Path) {
    let dir = d.join("config/presets/printers");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("test-printer.toml"),
        "id = \"my/test-printer\"\nbrand = \"Test\"\nmodel = \"Printer\"\n\
         [screen]\nresolution = [10000, 5000]\nsize_mm = [200.0, 100.0]\nmirror_y = true\n\
         [build]\nheight_mm = 200.0\n[file]\nformat = \"goo\"\n",
    )
    .unwrap();
}

#[test]
fn full_terminal_workflow() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    test_printer(d);
    let file = d.join("part.copal");
    let f = file.to_str().unwrap();

    ok_env(d, &["new", f, "--printer", "my/test-printer"]);
    ok_env(
        d,
        &["run", f, "object.add_cube", "size=10", "name=Test cube"],
    );
    ok_env(d, &["run", f, "object.move", "id=1", "x=-5"]);

    let script = d.join("steps.copalscript");
    std::fs::write(
        &script,
        "# rotate and drop\nobject.rotate id=1 x=45\nobject.drop id=1\n",
    )
    .unwrap();
    assert!(ok_env(d, &["script", f, script.to_str().unwrap()]).contains("Applied 2 commands"));

    let info: serde_json::Value = serde_json::from_str(&ok_env(d, &["--json", "info", f])).unwrap();
    assert_eq!(info["name"], "part");
    assert_eq!(info["printer"], "my/test-printer");
    assert_eq!(info["objects"][0]["name"], "Test cube");
    assert_eq!(info["objects"][0]["position"][0], -5.0);
    assert_eq!(info["objects"][0]["rotation_deg"][0], 45.0);
}

#[test]
fn dry_run_does_not_save() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let f = d.join("p.copal");
    let f = f.to_str().unwrap();
    ok_env(d, &["new", f]);
    ok_env(d, &["run", "--dry-run", f, "object.add_cube", "size=1"]);
    assert!(ok_env(d, &["info", f]).contains("Objects  0"));
}

#[test]
fn errors_exit_with_failure_and_a_message() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let f = d.join("p.copal");
    let f = f.to_str().unwrap();
    ok_env(d, &["new", f]);

    let out = cli_env(d, &["new", f]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("already exists"));

    let out = cli_env(d, &["run", f, "object.move", "id=42", "x=1"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no object with id 42"));

    let out = cli_env(d, &["info", "/definitely/missing.copal"]);
    assert!(!out.status.success());
    assert!(!Path::new("/definitely/missing.copal").exists());
}

#[test]
fn lists_commands() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let text = ok_env(d, &["commands"]);
    assert!(text.contains("object.add_cube"));
    let list: serde_json::Value =
        serde_json::from_str(&ok_env(d, &["--json", "commands"])).unwrap();
    assert!(list.as_array().unwrap().len() >= 10);
}

#[test]
fn settings_show_and_change() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_copal-cli"))
            .env("COPAL_CONFIG_DIR", dir.path())
            .args(args)
            .output()
            .unwrap()
    };
    let out = run(&["settings"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("theme  = default"));

    let out = run(&["settings", "theme=art", "mode=light"]);
    assert!(out.status.success());
    let out = run(&["--json", "settings"]);
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["theme"], "art");
    assert_eq!(v["mode"], "light");

    let out = run(&["settings", "theme=neon"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("default or art"));
}

#[test]
fn import_export_history_and_inspect() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    test_printer(d);
    let stl = d.join("block.stl");
    // A 4 × 4 × 2 mm block as ASCII STL.
    let mut text = String::from("solid block\n");
    let v = |x: f32, y: f32, z: f32| format!("vertex {x} {y} {z}\n");
    let quads = [
        [(0., 0., 0.), (0., 4., 0.), (4., 4., 0.), (4., 0., 0.)],
        [(0., 0., 2.), (4., 0., 2.), (4., 4., 2.), (0., 4., 2.)],
        [(0., 0., 0.), (4., 0., 0.), (4., 0., 2.), (0., 0., 2.)],
        [(0., 4., 0.), (0., 4., 2.), (4., 4., 2.), (4., 4., 0.)],
        [(0., 0., 0.), (0., 0., 2.), (0., 4., 2.), (0., 4., 0.)],
        [(4., 0., 0.), (4., 4., 0.), (4., 4., 2.), (4., 0., 2.)],
    ];
    for q in quads {
        for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            text.push_str("facet normal 0 0 0\nouter loop\n");
            for (x, y, z) in t {
                text.push_str(&v(x, y, z));
            }
            text.push_str("endloop\nendfacet\n");
        }
    }
    text.push_str("endsolid block\n");
    std::fs::write(&stl, text).unwrap();

    // No resin is shipped: a personal one in the config folder of this test.
    let resins = d.join("config").join("presets").join("resins");
    std::fs::create_dir_all(&resins).unwrap();
    std::fs::write(
        resins.join("test.toml"),
        "id = \"my/test\"\nbrand = \"My\"\nname = \"Test\"\n[[profiles]]\n\
         printer = \"my/test-printer\"\nlayer_height_mm = 0.03\n",
    )
    .unwrap();

    let project = d.join("job.copal");
    let p = project.to_str().unwrap();
    ok_env(
        d,
        &[
            "new",
            p,
            "--printer",
            "my/test-printer",
            "--resin",
            "my/test",
        ],
    );
    ok_env(
        d,
        &[
            "import",
            p,
            stl.to_str().unwrap(),
            stl.to_str().unwrap(),
            "--arrange",
        ],
    );
    let info: serde_json::Value = serde_json::from_str(&ok_env(d, &["--json", "info", p])).unwrap();
    assert_eq!(info["objects"].as_array().unwrap().len(), 2);
    assert!(
        (info["settings"]["print"]["layer_height_mm"]
            .as_f64()
            .unwrap()
            - 0.03)
            .abs()
            < 1e-6
    );

    let goo = d.join("job.goo");
    let out = ok_env(d, &["export", p, "-o", goo.to_str().unwrap()]);
    assert!(out.contains("67 layers"), "{out}");
    let listed = ok_env(d, &["history"]);
    assert!(listed.contains("job.goo"), "{listed}");
    let list: serde_json::Value = serde_json::from_str(&ok_env(d, &["--json", "history"])).unwrap();
    let id = list[0]["id"].as_str().unwrap().to_string();
    ok_env(d, &["history", "rate", &id, "5", "good"]);
    assert!(ok_env(d, &["history", "show", &id]).contains("printed well, 5/5"));
    let copy = d.join("again.copal");
    ok_env(d, &["history", "open", &id, copy.to_str().unwrap()]);
    let again: serde_json::Value =
        serde_json::from_str(&ok_env(d, &["--json", "info", copy.to_str().unwrap()])).unwrap();
    assert_eq!(again["objects"].as_array().unwrap().len(), 2);

    let png = d.join("layer.png");
    let shown = ok_env(
        d,
        &[
            "inspect",
            goo.to_str().unwrap(),
            "--layer",
            "10",
            "--png",
            png.to_str().unwrap(),
        ],
    );
    assert!(shown.contains("All 67 layers decode correctly"), "{shown}");
    assert!(png.exists());
}

#[test]
fn presets_save_and_load() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    test_printer(d);
    let a = d.join("a.copal");
    let b = d.join("b.copal");
    ok_env(
        d,
        &["new", a.to_str().unwrap(), "--printer", "my/test-printer"],
    );
    ok_env(
        d,
        &["new", b.to_str().unwrap(), "--printer", "my/test-printer"],
    );
    ok_env(
        d,
        &[
            "run",
            a.to_str().unwrap(),
            "print.set",
            "exposure_s=1.9",
            "bottom_layers=4",
        ],
    );
    ok_env(
        d,
        &[
            "presets",
            "save",
            a.to_str().unwrap(),
            "exposure",
            "My grey",
        ],
    );
    ok_env(
        d,
        &[
            "presets",
            "save",
            a.to_str().unwrap(),
            "resin",
            "Grey batch 24",
        ],
    );
    let list = ok_env(d, &["presets"]);
    assert!(
        list.contains("my-grey") && list.contains("grey-batch-24"),
        "{list}"
    );
    ok_env(
        d,
        &[
            "presets",
            "load",
            b.to_str().unwrap(),
            "exposure",
            "my-grey",
        ],
    );
    let info: serde_json::Value =
        serde_json::from_str(&ok_env(d, &["--json", "info", b.to_str().unwrap()])).unwrap();
    assert!((info["settings"]["print"]["exposure_s"].as_f64().unwrap() - 1.9).abs() < 1e-6);
    assert!(ok_env(d, &["resins"]).contains("my/grey-batch-24"));
    // Supports presets are personal too: save one from a, load it into b.
    ok_env(
        d,
        &[
            "presets",
            "save",
            a.to_str().unwrap(),
            "supports",
            "My heavy",
        ],
    );
    ok_env(
        d,
        &[
            "run",
            b.to_str().unwrap(),
            "supports.set",
            "tip_diameter_mm=0.2",
        ],
    );
    ok_env(
        d,
        &[
            "presets",
            "load",
            b.to_str().unwrap(),
            "supports",
            "my-heavy",
        ],
    );
    let info: serde_json::Value =
        serde_json::from_str(&ok_env(d, &["--json", "info", b.to_str().unwrap()])).unwrap();
    let tip = info["settings"]["supports"]["tip_diameter_mm"]
        .as_f64()
        .unwrap();
    assert!((tip - 0.45).abs() < 1e-6, "{tip}");
    // A preset that was never saved is refused.
    let out = cli_env(
        d,
        &["presets", "load", b.to_str().unwrap(), "supports", "heavy"],
    );
    assert!(!out.status.success());
    ok_env(d, &["presets", "delete", "exposure", "my-grey"]);
    assert!(!ok_env(d, &["presets"]).contains("my-grey"));
}

#[test]
fn printer_and_resin_templates_have_their_own_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    test_printer(d);
    let a = d.join("a.copal");
    ok_env(
        d,
        &["new", a.to_str().unwrap(), "--printer", "my/test-printer"],
    );
    // Save the project's printer as a template, then find it in the list.
    ok_env(
        d,
        &[
            "presets",
            "save",
            a.to_str().unwrap(),
            "printer",
            "Garage Saturn",
        ],
    );
    let printers = ok_env(d, &["printers"]);
    assert!(
        printers.contains("my/garage-saturn") && printers.contains("(yours)"),
        "{printers}"
    );
    let file = d.join("config/presets/printers/garage-saturn.toml");
    assert!(file.exists());
    // A template written by hand, imported from somewhere else.
    let shared = d.join("Shop Printer.toml");
    std::fs::write(
        &shared,
        "brand = \"Shop\"\n[screen]\nresolution = [2000, 1000]\nsize_mm = [120.0, 60.0]\n\
         [build]\nheight_mm = 100.0\n[file]\nformat = \"goo\"\n",
    )
    .unwrap();
    let out = ok_env(d, &["presets", "import", shared.to_str().unwrap()]);
    assert!(out.contains("Imported printer Shop Shop Printer"), "{out}");
    assert!(d.join("config/presets/printers/shop-printer.toml").exists());
    // Resins go to their own folder, next to the printers.
    let resin = d.join("Shop Resin.toml");
    std::fs::write(&resin, "[[profiles]]\nprinter = \"my/shop-printer\"\n").unwrap();
    ok_env(d, &["presets", "import", resin.to_str().unwrap()]);
    assert!(d.join("config/presets/resins/shop-resin.toml").exists());
    let folders = ok_env(d, &["presets", "folder"]);
    assert!(
        folders.contains("printers") && folders.contains("resins"),
        "{folders}"
    );
    // The imported printer works in a project, with its own plate size.
    ok_env(
        d,
        &[
            "presets",
            "load",
            a.to_str().unwrap(),
            "printer",
            "shop-printer",
        ],
    );
    let info: serde_json::Value =
        serde_json::from_str(&ok_env(d, &["--json", "info", a.to_str().unwrap()])).unwrap();
    assert_eq!(info["printer"], "my/shop-printer");
    assert!(ok_env(d, &["resins", "--printer", "my/shop-printer"]).contains("my/shop-resin"));
    ok_env(d, &["presets", "delete", "printer", "garage-saturn"]);
    assert!(!file.exists());
    assert!(!ok_env(d, &["printers"]).contains("my/garage-saturn"));
}

#[test]
fn a_printer_can_be_added_by_its_numbers() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let out = ok_env(
        d,
        &[
            "presets",
            "add",
            "printer",
            "Saturn 4 Ultra 16K",
            "brand=Elegoo",
            "resolution=15120,6230",
            "size=211.68,118.37",
            "height=220",
            "format=goo",
            "mirror_y=true",
            "tsmc=true",
        ],
    );
    assert!(out.contains("my/saturn-4-ultra-16k"), "{out}");
    let file = d.join("config/presets/printers/saturn-4-ultra-16k.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(
        text.contains("15120") && text.contains("6230") && text.contains("mirror_y = true"),
        "{text}"
    );
    // The brand is not repeated in the model.
    assert!(
        text.contains("brand = \"Elegoo\"") && text.contains("model = \"Saturn 4 Ultra 16K\""),
        "{text}"
    );
    assert!(ok_env(d, &["printers"]).contains("my/saturn-4-ultra-16k"));
    // A project can use it, with its own plate.
    let p = d.join("p.copal");
    ok_env(
        d,
        &[
            "new",
            p.to_str().unwrap(),
            "--printer",
            "my/saturn-4-ultra-16k",
        ],
    );
    let info: serde_json::Value =
        serde_json::from_str(&ok_env(d, &["--json", "info", p.to_str().unwrap()])).unwrap();
    assert_eq!(info["printer"], "my/saturn-4-ultra-16k");
    // Bad numbers are refused and nothing is written.
    let bad = cli_env(
        d,
        &[
            "presets",
            "add",
            "printer",
            "Broken",
            "resolution=0,100",
            "size=1,1",
            "height=1",
            "format=goo",
        ],
    );
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("resolution"));
    assert!(!d.join("config/presets/printers/broken.toml").exists());
}

#[test]
fn prepare_and_render_from_the_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    test_printer(d);
    let file = d.join("box.copal");
    let f = file.to_str().unwrap();
    ok_env(d, &["new", f, "--printer", "my/test-printer"]);
    ok_env(d, &["run", f, "object.add_cube", "x=40", "y=30", "z=24"]);
    ok_env(d, &["run", f, "object.prepare", "id=1", "hollow=true"]);
    let info: serde_json::Value = serde_json::from_str(&ok_env(d, &["--json", "info", f])).unwrap();
    let rot = &info["objects"][0]["rotation_deg"];
    assert!(rot[0] != 0.0 || rot[1] != 0.0, "the box was turned: {rot}");

    // A picture of the plate, from any side.
    let png = d.join("box.png");
    let out = ok_env(
        d,
        &[
            "render",
            f,
            "-o",
            png.to_str().unwrap(),
            "--view",
            "front",
            "--size",
            "200",
        ],
    );
    assert!(out.contains("Saved"), "{out}");
    let bytes = std::fs::read(&png).unwrap();
    assert_eq!(&bytes[1..4], b"PNG");
    let bad = cli_env(d, &["render", f, "--view", "sideways"]);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("unknown view"));
}
