use super::wine::{SyncMode, UpscaleMode, WinePrefixInfo, is_windows_binary};
use std::path::PathBuf;

fn map_wine_app(app_bin: String, app_args: Option<Vec<String>>) -> (String, Vec<String>) {
  if !is_windows_binary(&app_bin) {
    return (app_bin, app_args.unwrap_or_default());
  }
  let new_args: Vec<String> = if let Some(mut args) = app_args {
    args.insert(0, app_bin);
    args
  } else {
    vec![app_bin]
  };
  return ("wine".to_string(), new_args);
}

fn map_wait_command(
  app_bin: String,
  app_args: Vec<String>,
  process_names: Option<Vec<String>>,
) -> (String, Vec<String>) {
  match process_names {
    Some(process_names) => {
      let current_exe = std::env::current_exe()
        .ok()
        .map(|path| path.to_string_lossy().to_string())
        .expect("current executable path should be available");
      let mut new_args: Vec<String> = vec![
        "wait".into(),
        "-w".into(),
        process_names.join(","),
        app_bin,
        "--".into(),
      ];
      new_args.extend(app_args);
      (current_exe, new_args)
    }
    None => (app_bin, app_args),
  }
}

pub enum LaunchParams {
  /// The root directory will be mounted without any app directory.
  Unconfigured,
  /// Only the app directory is mounted; no command will be executed.
  AppDirOnly { read_only: bool, app_dir: String },
  /// App directory is mounted and specified command will be executed.
  AppDirWithCommand {
    read_only: bool,
    app_dir: String,
    app_bin: String,
    app_args: Vec<String>,
  },
}

impl LaunchParams {
  pub fn from_options(
    read_only: bool,
    app_dir: Option<String>,
    app_bin: Option<String>,
    app_args: Option<Vec<String>>,
    process_names: Option<Vec<String>>,
  ) -> Self {
    let Some(app_dir) = app_dir else {
      return LaunchParams::Unconfigured;
    };
    let Some(app_bin) = app_bin else {
      return LaunchParams::AppDirOnly { read_only, app_dir };
    };
    let (bin, args) = map_wine_app(app_bin, app_args);
    let (bin, args) = map_wait_command(bin, args, process_names);
    LaunchParams::AppDirWithCommand {
      read_only,
      app_dir,
      app_bin: bin,
      app_args: args,
    }
  }
}

// TODO: detect GPUs and configure environment to use the dedicated GPU, currently bottles uses
// lspci and grep, however it does not seem to work in many scenarios. See
// https://github.com/bottlesdevs/Bottles/blob/540f6fc0d4c2853e2a62cab98548ce3210c7352a/bottles/backend/utils/gpu.py.
pub struct LaunchConfig {
  /// Full path to the wine runner.
  pub runner_path: Option<PathBuf>,
  /// Paths and user information for the Wine prefix.
  pub prefix_info: Option<WinePrefixInfo>,
  /// Application to execute inside the sandbox, if not set, a shell will be started instead.
  pub launch_params: LaunchParams,
  /// Optional upscale mode (needs to be supported by the runner).
  pub upscale_mode: Option<UpscaleMode>,
  /// Optional Wine sync mode.
  pub sync_mode: Option<SyncMode>,
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn resolves_native_wine_and_shell_launches() {
    let app_dir = Some("/games".to_string());
    let args = Some(vec!["--fullscreen".into(), "level".into()]);
    for (binary, program, expected) in [
      ("game", "game", vec!["--fullscreen", "level"]),
      ("game.exe", "wine", vec!["game.exe", "--fullscreen", "level"]),
    ] {
      let params =
        LaunchParams::from_options(true, app_dir.clone(), Some(binary.into()), args.clone(), None);
      let LaunchParams::AppDirWithCommand {
        app_bin, app_args, ..
      } = params
      else {
        panic!("app directory and binary should select a command");
      };
      assert_eq!(app_bin, program);
      assert_eq!(app_args, expected);
    }
    let shell = LaunchParams::from_options(true, app_dir, None, None, None);
    assert!(matches!(shell, LaunchParams::AppDirOnly { .. }));
    let shell = LaunchParams::from_options(true, None, None, None, None);
    assert!(matches!(shell, LaunchParams::Unconfigured));
  }
}
