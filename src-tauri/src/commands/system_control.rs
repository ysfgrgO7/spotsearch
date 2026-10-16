use std::process::Command;
use tauri::command;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct SystemActionResult {
    pub success: bool,
    pub message: String,
}

#[command]
pub fn execute_system_intent(action: String) -> SystemActionResult {
    let action_clean = action.trim().to_lowercase();

    match action_clean.as_str() {
        "lock" => lock_screen(),
        "logout" => logout_user(),
        "reboot" | "restart" => reboot_system(),
        "shutdown" | "poweroff" => shutdown_system(),
        "sleep" | "suspend" => suspend_system(),
        "volume_up" => change_volume(5),
        "volume_down" => change_volume(-5),
        "volume_mute" | "mute" => toggle_mute(),
        "media_play_pause" | "play_pause" => media_control("play-pause"),
        "media_next" | "next" => media_control("next"),
        "media_prev" | "prev" => media_control("previous"),
        _ => SystemActionResult {
            success: false,
            message: format!("Unknown system intent: {}", action),
        },
    }
}

fn lock_screen() -> SystemActionResult {
    #[cfg(target_os = "windows")]
    {
        let res = Command::new("rundll32.exe")
            .args(["user32.dll,LockWorkStation"])
            .spawn();
        return handle_result(res, "Screen locked");
    }

    #[cfg(not(target_os = "windows"))]
    {
        // Try common Linux screen lockers
        let lockers = vec![
            ("loginctl", vec!["lock-session"]),
            ("xdg-screensaver", vec!["lock"]),
            ("kscreenlocker_greet", vec![]),
            ("gnome-screensaver-command", vec!["-l"]),
            ("i3lock", vec![]),
            ("swaylock", vec![]),
        ];

        for (cmd, args) in lockers {
            if Command::new(cmd).args(&args).spawn().is_ok() {
                return SystemActionResult {
                    success: true,
                    message: format!("Locked screen using {}", cmd),
                };
            }
        }

        SystemActionResult {
            success: false,
            message: "No supported screen locker found on Linux".to_string(),
        }
    }
}

fn logout_user() -> SystemActionResult {
    #[cfg(target_os = "windows")]
    {
        let res = Command::new("shutdown").args(["/l"]).spawn();
        return handle_result(res, "Logged out");
    }

    #[cfg(not(target_os = "windows"))]
    {
        let res = Command::new("loginctl").args(["terminate-user", ""]).spawn();
        if res.is_ok() {
            return SystemActionResult {
                success: true,
                message: "Session terminated via loginctl".to_string(),
            };
        }

        let res_pkill = Command::new("pkill").args(["-KILL", "-u", "$USER"]).spawn();
        handle_result(res_pkill, "Session ended")
    }
}

fn reboot_system() -> SystemActionResult {
    #[cfg(target_os = "windows")]
    {
        let res = Command::new("shutdown").args(["/r", "/t", "0"]).spawn();
        return handle_result(res, "Rebooting system...");
    }

    #[cfg(not(target_os = "windows"))]
    {
        let res = Command::new("systemctl").arg("reboot").spawn();
        handle_result(res, "Rebooting system...")
    }
}

fn shutdown_system() -> SystemActionResult {
    #[cfg(target_os = "windows")]
    {
        let res = Command::new("shutdown").args(["/s", "/t", "0"]).spawn();
        return handle_result(res, "Shutting down system...");
    }

    #[cfg(not(target_os = "windows"))]
    {
        let res = Command::new("systemctl").arg("poweroff").spawn();
        handle_result(res, "Shutting down system...")
    }
}

fn suspend_system() -> SystemActionResult {
    #[cfg(target_os = "windows")]
    {
        let res = Command::new("rundll32.exe")
            .args(["powrprof.dll,SetSuspendState", "0,1,0"])
            .spawn();
        return handle_result(res, "System suspended");
    }

    #[cfg(not(target_os = "windows"))]
    {
        let res = Command::new("systemctl").arg("suspend").spawn();
        handle_result(res, "System suspended")
    }
}

fn change_volume(percent_delta: i32) -> SystemActionResult {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let key_code = if percent_delta > 0 { 175 } else { 174 };
        let script = format!(
            "$wsh = New-Object -ComObject WScript.Shell; 1..{} | % {{ $wsh.SendKeys([char]{}) }}",
            (percent_delta.abs() / 2).max(1),
            key_code
        );
        let res = Command::new("powershell")
            .args(["-Command", &script])
            .creation_flags(crate::commands::CREATE_NO_WINDOW)
            .spawn();
        return handle_result(res, "Adjusted volume");
    }

    #[cfg(not(target_os = "windows"))]
    {
        // Try Pipewire/PulseAudio wpctl or pactl
        let delta_str = if percent_delta > 0 {
            format!("+{}%", percent_delta)
        } else {
            format!("-{}%", percent_delta.abs())
        };

        if Command::new("wpctl").args(["set-volume", "@DEFAULT_AUDIO_SINK@", &delta_str]).spawn().is_ok() {
            return SystemActionResult {
                success: true,
                message: format!("Volume changed {}", delta_str),
            };
        }

        if Command::new("pactl").args(["set-sink-volume", "@DEFAULT_SINK@", &delta_str]).spawn().is_ok() {
            return SystemActionResult {
                success: true,
                message: format!("Volume changed {}", delta_str),
            };
        }

        if Command::new("amixer").args(["set", "Master", &delta_str]).spawn().is_ok() {
            return SystemActionResult {
                success: true,
                message: format!("Volume changed {}", delta_str),
            };
        }

        SystemActionResult {
            success: false,
            message: "No supported audio controller (wpctl/pactl/amixer) found".to_string(),
        }
    }
}

fn toggle_mute() -> SystemActionResult {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let script = "$wsh = New-Object -ComObject WScript.Shell; $wsh.SendKeys([char]173)";
        let res = Command::new("powershell")
            .args(["-Command", script])
            .creation_flags(crate::commands::CREATE_NO_WINDOW)
            .spawn();
        return handle_result(res, "Toggled audio mute");
    }

    #[cfg(not(target_os = "windows"))]
    {
        if Command::new("wpctl").args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]).spawn().is_ok() {
            return SystemActionResult {
                success: true,
                message: "Mute toggled via wpctl".to_string(),
            };
        }

        if Command::new("pactl").args(["set-sink-mute", "@DEFAULT_SINK@", "toggle"]).spawn().is_ok() {
            return SystemActionResult {
                success: true,
                message: "Mute toggled via pactl".to_string(),
            };
        }

        SystemActionResult {
            success: false,
            message: "No audio control utility found".to_string(),
        }
    }
}

fn media_control(action: &str) -> SystemActionResult {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let key_code = match action {
            "play-pause" => 179,
            "next" => 176,
            "previous" => 177,
            _ => 179,
        };
        let script = format!("$wsh = New-Object -ComObject WScript.Shell; $wsh.SendKeys([char]{})", key_code);
        let res = Command::new("powershell")
            .args(["-Command", &script])
            .creation_flags(crate::commands::CREATE_NO_WINDOW)
            .spawn();
        return handle_result(res, &format!("Media action: {}", action));
    }

    #[cfg(not(target_os = "windows"))]
    {
        if Command::new("playerctl").arg(action).spawn().is_ok() {
            return SystemActionResult {
                success: true,
                message: format!("Media {} sent via playerctl", action),
            };
        }

        SystemActionResult {
            success: false,
            message: "playerctl is not installed".to_string(),
        }
    }
}

fn handle_result(res: std::io::Result<std::process::Child>, msg: &str) -> SystemActionResult {
    match res {
        Ok(_) => SystemActionResult {
            success: true,
            message: msg.to_string(),
        },
        Err(e) => SystemActionResult {
            success: false,
            message: format!("Action failed: {}", e),
        },
    }
}
