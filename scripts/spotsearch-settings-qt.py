#!/usr/bin/env python3
import sys
import json
from pathlib import Path
from PySide6.QtWidgets import (
    QApplication, QMainWindow, QWidget, QVBoxLayout, QHBoxLayout,
    QTabWidget, QLabel, QLineEdit, QCheckBox, QPushButton, QFormLayout,
    QGroupBox, QSpinBox, QMessageBox, QColorDialog, QTextEdit
)
from PySide6.QtCore import Qt
from PySide6.QtGui import QColor, QFont

CONFIG_DIR = Path.home() / ".config" / "spotsearch"
CONFIG_FILE = CONFIG_DIR / "config.json"

DEFAULT_CONFIG = {
    "theme": {
        "bg_color": "#2b2b2b",
        "text_color": "#f4f4f5",
        "text_dim": "#a1a1aa",
        "accent_bg": "rgba(139, 92, 246, 0.15)",
        "accent_bar": "#8560f6",
        "glow_color": "rgba(139, 92, 246, 0.12)",
        "border_radius": 28,
        "backdrop_blur": 0
    },
    "search_paths": [str(Path.home())],
    "excluded_dirs": [
        "node_modules", ".git", ".cache", ".cargo", ".npm", ".rustup",
        "target", "Trash", ".local", ".config", ".mozilla", ".thunderbird",
        "__pycache__", ".pycache", ".venv", "venv", "env", ".env"
    ],
    "excluded_extensions": [
        "o", "so", "a", "dylib", "pyc", "pyo", "class", "jar", "lock", "log", "tmp"
    ],
    "max_depth": 7,
    "hide_on_blur": True,
    "enable_shortcut": False,
    "shortcut": "Alt+Shift+Space",
    "web_browser": "default",
    "web_search_template": "https://www.google.com/search?q={query}",
    "terminal": "default",
    "terminal_apps": ["vim", "neovim", "nvim", "btop", "htop", "nano"],
    "enable_ai_indexing": True
}

def load_config():
    if CONFIG_FILE.exists():
        try:
            with open(CONFIG_FILE, "r", encoding="utf-8") as f:
                data = json.load(f)
                config = DEFAULT_CONFIG.copy()
                config.update(data)
                if "theme" in data:
                    config["theme"] = DEFAULT_CONFIG["theme"].copy()
                    config["theme"].update(data["theme"])
                return config
        except Exception as e:
            print(f"Error loading config: {e}")
    return DEFAULT_CONFIG.copy()

def save_config(config):
    CONFIG_DIR.mkdir(parents=True, exist_ok=True)
    with open(CONFIG_FILE, "w", encoding="utf-8") as f:
        json.dump(config, f, indent=2)

class QtSettingsWindow(QMainWindow):
    def __init__(self):
        super().__init__()
        self.config = load_config()
        self.init_ui()

    def init_ui(self):
        self.setWindowTitle("SpotSearch Settings (Qt Native)")
        self.resize(700, 600)

        central_widget = QWidget()
        self.setCentralWidget(central_widget)
        main_layout = QVBoxLayout(central_widget)

        # Tab Widget
        tabs = QTabWidget()
        main_layout.addWidget(tabs)

        # -------------------------------------------------------------
        # Tab 1: General
        # -------------------------------------------------------------
        general_tab = QWidget()
        gen_layout = QVBoxLayout(general_tab)
        
        gen_group = QGroupBox("General & Window Behavior")
        gen_form = QFormLayout()

        self.hide_on_blur_cb = QCheckBox("Hide SpotSearch launcher when focus is lost")
        self.hide_on_blur_cb.setChecked(self.config.get("hide_on_blur", True))
        gen_form.addRow("Hide on Blur:", self.hide_on_blur_cb)

        self.enable_shortcut_cb = QCheckBox("Enable Global Hotkey Shortcut (Beta)")
        self.enable_shortcut_cb.setChecked(self.config.get("enable_shortcut", False))
        gen_form.addRow("Hotkey Status:", self.enable_shortcut_cb)

        self.shortcut_input = QLineEdit(self.config.get("shortcut", "Alt+Shift+Space"))
        gen_form.addRow("Shortcut Combination:", self.shortcut_input)

        gen_group.setLayout(gen_form)
        gen_layout.addWidget(gen_group)
        gen_layout.addStretch()
        tabs.addTab(general_tab, "General")

        # -------------------------------------------------------------
        # Tab 2: Appearance & UI Theme
        # -------------------------------------------------------------
        ui_tab = QWidget()
        ui_layout = QVBoxLayout(ui_tab)

        theme_group = QGroupBox("UI Theme & Colors")
        theme_form = QFormLayout()

        theme_data = self.config.get("theme", DEFAULT_CONFIG["theme"])

        # BG Color
        self.bg_color_btn = QPushButton(theme_data.get("bg_color", "#2b2b2b"))
        self.bg_color_btn.clicked.connect(lambda: self.pick_color(self.bg_color_btn))
        theme_form.addRow("Background Color:", self.bg_color_btn)

        # Text Color
        self.text_color_btn = QPushButton(theme_data.get("text_color", "#f4f4f5"))
        self.text_color_btn.clicked.connect(lambda: self.pick_color(self.text_color_btn))
        theme_form.addRow("Primary Text Color:", self.text_color_btn)

        # Dim Text Color
        self.text_dim_btn = QPushButton(theme_data.get("text_dim", "#a1a1aa"))
        self.text_dim_btn.clicked.connect(lambda: self.pick_color(self.text_dim_btn))
        theme_form.addRow("Muted Text Color:", self.text_dim_btn)

        # Accent Bar Color
        self.accent_bar_btn = QPushButton(theme_data.get("accent_bar", "#8560f6"))
        self.accent_bar_btn.clicked.connect(lambda: self.pick_color(self.accent_bar_btn))
        theme_form.addRow("Accent Theme Color:", self.accent_bar_btn)

        # Border Radius
        self.border_radius_spin = QSpinBox()
        self.border_radius_spin.setRange(0, 50)
        self.border_radius_spin.setValue(theme_data.get("border_radius", 28))
        theme_form.addRow("Border Radius (px):", self.border_radius_spin)

        # Backdrop Blur
        self.backdrop_blur_spin = QSpinBox()
        self.backdrop_blur_spin.setRange(0, 50)
        self.backdrop_blur_spin.setValue(theme_data.get("backdrop_blur", 0))
        theme_form.addRow("Backdrop Blur (px):", self.backdrop_blur_spin)

        theme_group.setLayout(theme_form)
        ui_layout.addWidget(theme_group)
        ui_layout.addStretch()
        tabs.addTab(ui_tab, "Appearance")

        # -------------------------------------------------------------
        # Tab 3: AI Settings & Antigravity
        # -------------------------------------------------------------
        ai_tab = QWidget()
        ai_layout = QVBoxLayout(ai_tab)

        # Local AI Group
        local_ai_group = QGroupBox("On-Device Local AI Indexing")
        local_ai_form = QFormLayout()

        self.ai_indexing_cb = QCheckBox("Enable AI Embeddings & Semantic Search (Local WebAssembly Transformers)")
        self.ai_indexing_cb.setChecked(self.config.get("enable_ai_indexing", True))
        local_ai_form.addRow("Semantic Search:", self.ai_indexing_cb)

        local_ai_group.setLayout(local_ai_form)
        ai_layout.addWidget(local_ai_group)

        # Antigravity Group
        agy_group = QGroupBox("Google Antigravity Agentic CLI Integration")
        agy_layout = QVBoxLayout()
        
        agy_desc = QLabel("Connects SpotSearch to Google's Antigravity agentic engine for system intents, smart natural language actions, and autonomous workflows.")
        agy_desc.setWordWrap(True)
        agy_layout.addWidget(agy_desc)

        agy_status_lbl = QLabel("• Antigravity Engine: Integrated & Active")
        agy_status_lbl.setStyleSheet("color: #10b981; font-weight: bold;")
        agy_layout.addWidget(agy_status_lbl)

        agy_group.setLayout(agy_layout)
        ai_layout.addWidget(agy_group)
        ai_layout.addStretch()

        tabs.addTab(ai_tab, "AI Settings")

        # -------------------------------------------------------------
        # Tab 4: Search & Indexing Paths
        # -------------------------------------------------------------
        search_tab = QWidget()
        search_layout = QVBoxLayout(search_tab)
        
        search_group = QGroupBox("Search Paths & Exclusions")
        search_form = QFormLayout()

        paths_str = ", ".join(self.config.get("search_paths", []))
        self.search_paths_input = QLineEdit(paths_str)
        search_form.addRow("Search Paths:", self.search_paths_input)

        excl_dirs_str = ", ".join(self.config.get("excluded_dirs", []))
        self.excl_dirs_input = QLineEdit(excl_dirs_str)
        search_form.addRow("Excluded Folders:", self.excl_dirs_input)

        excl_exts_str = ", ".join(self.config.get("excluded_extensions", []))
        self.excl_exts_input = QLineEdit(excl_exts_str)
        search_form.addRow("Excluded Extensions:", self.excl_exts_input)

        self.max_depth_spin = QSpinBox()
        self.max_depth_spin.setRange(1, 20)
        self.max_depth_spin.setValue(self.config.get("max_depth", 7))
        search_form.addRow("Max Directory Depth:", self.max_depth_spin)

        search_group.setLayout(search_form)
        search_layout.addWidget(search_group)
        search_layout.addStretch()
        tabs.addTab(search_tab, "Indexing")

        # -------------------------------------------------------------
        # Tab 5: Terminal & Integrations
        # -------------------------------------------------------------
        apps_tab = QWidget()
        apps_layout = QVBoxLayout(apps_tab)
        
        apps_group = QGroupBox("Terminal & External Applications")
        apps_form = QFormLayout()

        self.web_browser_input = QLineEdit(self.config.get("web_browser", "default"))
        apps_form.addRow("Web Browser:", self.web_browser_input)

        self.web_search_input = QLineEdit(self.config.get("web_search_template", "https://www.google.com/search?q={query}"))
        apps_form.addRow("Search Template:", self.web_search_input)

        self.terminal_input = QLineEdit(self.config.get("terminal", "default"))
        apps_form.addRow("Terminal Emulator:", self.terminal_input)

        term_apps_str = ", ".join(self.config.get("terminal_apps", []))
        self.term_apps_input = QLineEdit(term_apps_str)
        apps_form.addRow("Terminal CLI Apps:", self.term_apps_input)

        apps_group.setLayout(apps_form)
        apps_layout.addWidget(apps_group)
        apps_layout.addStretch()
        tabs.addTab(apps_tab, "Integrations")

        # Buttons (Save / Cancel)
        btn_layout = QHBoxLayout()
        btn_layout.addStretch()

        cancel_btn = QPushButton("Cancel")
        cancel_btn.clicked.connect(self.close)
        btn_layout.addWidget(cancel_btn)

        save_btn = QPushButton("Save Settings")
        save_btn.setDefault(True)
        save_btn.clicked.connect(self.on_save)
        btn_layout.addWidget(save_btn)

        main_layout.addLayout(btn_layout)

    def pick_color(self, button):
        initial_color = QColor(button.text())
        color = QColorDialog.getColor(initial_color, self, "Select Color")
        if color.isValid():
            button.setText(color.name())

    def on_save(self):
        self.config["hide_on_blur"] = self.hide_on_blur_cb.isChecked()
        self.config["enable_shortcut"] = self.enable_shortcut_cb.isChecked()
        self.config["shortcut"] = self.shortcut_input.text().strip()

        # Save Theme UI settings
        self.config["theme"]["bg_color"] = self.bg_color_btn.text()
        self.config["theme"]["text_color"] = self.text_color_btn.text()
        self.config["theme"]["text_dim"] = self.text_dim_btn.text()
        self.config["theme"]["accent_bar"] = self.accent_bar_btn.text()
        self.config["theme"]["border_radius"] = self.border_radius_spin.value()
        self.config["theme"]["backdrop_blur"] = self.backdrop_blur_spin.value()

        # Save AI settings
        self.config["enable_ai_indexing"] = self.ai_indexing_cb.isChecked()

        # Save Indexing settings
        self.config["search_paths"] = [s.strip() for s in self.search_paths_input.text().split(",") if s.strip()]
        self.config["excluded_dirs"] = [s.strip() for s in self.excl_dirs_input.text().split(",") if s.strip()]
        self.config["excluded_extensions"] = [s.strip() for s in self.excl_exts_input.text().split(",") if s.strip()]
        self.config["max_depth"] = self.max_depth_spin.value()

        # Save Integration settings
        self.config["web_browser"] = self.web_browser_input.text().strip()
        self.config["web_search_template"] = self.web_search_input.text().strip()
        self.config["terminal"] = self.terminal_input.text().strip()
        self.config["terminal_apps"] = [s.strip() for s in self.term_apps_input.text().split(",") if s.strip()]

        save_config(self.config)
        QMessageBox.information(self, "Settings Saved", "SpotSearch settings have been saved successfully.")
        self.close()

def main():
    app = QApplication(sys.argv)
    window = QtSettingsWindow()
    window.show()
    sys.exit(app.exec())

if __name__ == "__main__":
    main()
