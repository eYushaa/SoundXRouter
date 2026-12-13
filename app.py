import sys
import os
import threading
import json
import ctypes
import locale
from flask import Flask, render_template, jsonify, request
from PyQt5.QtWidgets import QApplication, QMainWindow, QVBoxLayout, QWidget
from PyQt5.QtWebEngineWidgets import QWebEngineView, QWebEnginePage
from PyQt5.QtCore import Qt, QUrl, QPoint, pyqtSlot, QObject, pyqtSignal
from PyQt5.QtGui import QIcon
from audio_manager import AudioManager

# --- Windowed Environment Output Protection ---
if sys.stdout is None:
    sys.stdout = open(os.devnull, 'w', encoding='utf-8')
if sys.stderr is None:
    sys.stderr = open(os.devnull, 'w', encoding='utf-8')

# --- Flask App Setup ---
if sys.platform.startswith("win"):
    try:
        ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID("SoundXRouter.App")
    except Exception:
        pass

if getattr(sys, 'frozen', False):
    template_folder = os.path.join(sys._MEIPASS, 'templates')
    static_folder = os.path.join(sys._MEIPASS, 'static')
    app = Flask(__name__, template_folder=template_folder, static_folder=static_folder)
    BASE_DIR = sys._MEIPASS
else:
    app = Flask(__name__)
    BASE_DIR = os.path.dirname(os.path.abspath(__file__))

app.config['SEND_FILE_MAX_AGE_DEFAULT'] = 0

@app.after_request
def add_cache_headers(response):
    response.headers['Cache-Control'] = 'no-store, no-cache, must-revalidate, max-age=0'
    response.headers['Pragma'] = 'no-cache'
    response.headers['Expires'] = '0'
    return response

manager = AudioManager()
EXE_DIR = os.path.dirname(sys.executable) if getattr(sys, 'frozen', False) else os.path.dirname(os.path.abspath(__file__))
SOUNDS_DIR = os.path.join(EXE_DIR, "sounds")
PRESETS_FILE = os.path.join(EXE_DIR, "presets.json")
CONFIG_FILE = os.path.join(EXE_DIR, "config.json")
APP_ICON_PATH = os.path.join(BASE_DIR, "static", "logo.ico")
CURRENT_VERSION = "V1.0.4"
UPDATE_URL = "https://api.github.com/repos/eYushaa/SoundXRouter/releases/latest"
SUPPORTED_LANGUAGES = {"tr", "en", "ar", "ru", "zh", "ja", "he", "fr", "de", "es"}

def get_system_language() -> str:
    """Detect the primary OS UI language; fall back to 'en' if unsupported."""
    raw_loc = None
    if sys.platform.startswith("win"):
        try:
            lcid = ctypes.windll.kernel32.GetUserDefaultUILanguage()
            raw_loc = locale.windows_locale.get(lcid)
        except Exception:
            raw_loc = None
    if not raw_loc:
        try:
            raw_loc = locale.getlocale()[0]
        except Exception:
            raw_loc = None
    if not raw_loc:
        return "en"
    code = raw_loc.strip().lower().replace("-", "_").split("_")[0]
    if code == "iw":
        code = "he"
    return code if code in SUPPORTED_LANGUAGES else "en"

def load_config():
    defaults = {
        "driver_name": None,
        "driver_index": None,
        "input_name": None,
        "input_id": None,
        "output_name": "CABLE Input (VB-Audio Virtual Cable)",
        "output_id": None,
        "monitor_name": None,
        "monitor_id": None,
        "monitor_enabled": False,
        "monitor_volume": 80,
        "mic_volume": 100,
        "mic_muted": False,
        "volume": 20,
        "active_apps": [],
        "tutorial_completed": False
    }
    if not os.path.exists(CONFIG_FILE):
        return defaults
    try:
        with open(CONFIG_FILE, 'r', encoding='utf-8') as f:
            cfg = json.load(f)
            defaults.update(cfg)
            return defaults
    except Exception as e:
        print(f"Error loading config.json: {e}")
        return defaults

def save_config(updates):
    cfg = load_config()
    if isinstance(updates, dict):
        cfg.update(updates)
    try:
        with open(CONFIG_FILE, 'w', encoding='utf-8') as f:
            json.dump(cfg, f, ensure_ascii=False, indent=2)
    except Exception as e:
        print(f"Error saving config.json: {e}")
    return cfg

def sync_saved_apps():
    states = manager.get_app_states()
    saved = [
        {
            "name": s["name"],
            "raw_name": s.get("raw_name", s["name"]),
            "volume": s["volume"],
            "muted": s["muted"]
        }
        for s in states
    ]
    save_config({"active_apps": saved})

@app.route('/api/version')
def get_version():
    return jsonify({"version": CURRENT_VERSION})

@app.route('/api/config/get', methods=['GET'])
def api_get_config():
    return jsonify(load_config())

@app.route('/api/config/save', methods=['POST'])
def api_save_config():
    data = request.json or {}
    updated = save_config(data)
    return jsonify({"status": "ok", "config": updated})

@app.route('/api/check_update')
def check_update():
    try:
        return jsonify({
            "current": CURRENT_VERSION,
            "latest": CURRENT_VERSION,
            "update_available": False,
            "download_url": "https://github.com/eYushaa/SoundXRouter/releases/latest",
            "message": f"You are using the latest version ({CURRENT_VERSION})."
        })
    except Exception as e:
        return jsonify({"error": str(e)}), 500

@app.route('/api/open_url', methods=['POST'])
def open_url():
    data = request.json
    url = data.get('url')
    if url:
        import webbrowser
        webbrowser.open(url)
    return jsonify({"status": "opened"})

def load_presets():
    if not os.path.exists(PRESETS_FILE):
        return []
    try:
        with open(PRESETS_FILE, 'r', encoding='utf-8') as f:
            return json.load(f)
    except Exception:
        return []

def save_presets(presets):
    with open(PRESETS_FILE, 'w', encoding='utf-8') as f:
        json.dump(presets, f, ensure_ascii=False, indent=2)

@app.route('/')
def index():
    return render_template('index.html')

@app.route('/api/init')
def init_data():
    cfg = load_config()
    # If app mixer has no active sources, restore saved apps
    if not manager.get_app_states() and cfg.get("active_apps"):
        manager.restore_saved_apps(cfg["active_apps"])

    return jsonify({
        "config": cfg,
        "system_lang": get_system_language(),
        "host_apis": manager.get_host_apis(),
        "devices": manager.get_devices(),
        "sounds": get_sound_files(),
        "soundx_info": manager.get_soundx_info(),
        "app_states": manager.get_app_states(),
        "available_apps": manager.get_available_apps(),
        "is_running": manager.get_status() == "running"
    })

@app.route('/api/sounds')
def get_sounds():
    return jsonify(get_sound_files())

def get_sound_files():
    if not os.path.exists(SOUNDS_DIR):
        os.makedirs(SOUNDS_DIR)
    files = [f for f in os.listdir(SOUNDS_DIR) if f.lower().endswith(('.mp3', '.wav', '.flac', '.ogg'))]
    return files

@app.errorhandler(500)
def handle_500(e):
    return jsonify({"status": "error", "message": "Internal Server Error"}), 500

@app.errorhandler(404)
def handle_404(e):
    return jsonify({"status": "error", "message": "Endpoint Not Found"}), 404

@app.route('/api/start', methods=['POST'])
def start_engine():
    try:
        data = request.json or {}
        manager.stop_preview()
        input_id = data.get('input_id')
        output_id = data.get('output_id')
        monitor_id = data.get('monitor_id')
        vol = data.get('volume', 20)
        mic_vol = data.get('mic_volume', 100)
        mon_enabled = data.get('monitor_enabled', False)
        mon_vol = data.get('monitor_volume', 100)
        
        manager.set_config(
            input_id=input_id,
            output_id=output_id,
            noise_path=os.path.join(SOUNDS_DIR, data['sound']) if data.get('sound') else None,
            volume=vol,
            mic_volume=mic_vol,
            monitor_id=monitor_id,
            monitor_enabled=mon_enabled,
            monitor_volume=mon_vol
        )
        result = manager.start()
        
        save_config({
            "input_id": input_id,
            "input_name": manager.get_device_name(input_id),
            "output_id": output_id,
            "output_name": manager.get_device_name(output_id),
            "monitor_id": monitor_id,
            "monitor_name": manager.get_device_name(monitor_id),
            "monitor_enabled": mon_enabled,
            "monitor_volume": mon_vol,
            "volume": vol,
            "mic_volume": mic_vol
        })
        return jsonify(result)
    except Exception as e:
        import traceback
        traceback.print_exc()
        return jsonify({"status": "error", "message": str(e)}), 500

@app.route('/api/stop', methods=['POST'])
def stop_engine():
    return jsonify(manager.stop())

@app.route('/api/routing/apply', methods=['POST'])
def apply_live_routing():
    try:
        data = request.json or {}
        input_id = data.get('input_id')
        output_id = data.get('output_id')
        monitor_id = data.get('monitor_id')
        vol = data.get('volume', 20)
        mic_vol = data.get('mic_volume', 100)
        mic_muted = data.get('mic_muted', None)
        mon_enabled = data.get('monitor_enabled', False)
        mon_vol = data.get('monitor_volume', 100)
        sound_name = data.get('sound')
        noise_path = os.path.join(SOUNDS_DIR, sound_name) if sound_name else None

        result = manager.apply_live_config(
            input_id=input_id,
            output_id=output_id,
            noise_path=noise_path,
            volume=vol,
            mic_volume=mic_vol,
            mic_muted=mic_muted,
            monitor_id=monitor_id,
            monitor_enabled=mon_enabled,
            monitor_volume=mon_vol
        )

        cfg_update = {
            "input_id": input_id,
            "input_name": manager.get_device_name(input_id),
            "output_id": output_id,
            "output_name": manager.get_device_name(output_id),
            "monitor_id": monitor_id,
            "monitor_name": manager.get_device_name(monitor_id),
            "monitor_enabled": mon_enabled,
            "monitor_volume": mon_vol,
            "volume": vol,
            "mic_volume": mic_vol
        }
        if mic_muted is not None:
            cfg_update["mic_muted"] = bool(mic_muted)
        save_config(cfg_update)
        return jsonify(result)
    except Exception as e:
        import traceback
        traceback.print_exc()
        return jsonify({"status": "error", "message": str(e)}), 500

@app.route('/api/update_volume', methods=['POST'])
def update_volume():
    data = request.json
    vol = float(data.get('volume', 20))
    if manager.engine and manager.engine.running:
        manager.engine.noise_volume = vol / 100.0
    save_config({"volume": vol})
    return jsonify({"status": "ok"})

@app.route('/api/apps/available', methods=['GET'])
def get_available_apps():
    return jsonify(manager.get_available_apps())

@app.route('/api/apps/add', methods=['POST'])
def add_app():
    data = request.json
    pid = int(data.get('pid'))
    name = data.get('name', f'Process_{pid}')
    raw_name = data.get('raw_name', '')
    volume = float(data.get('volume', 1.0))
    res = manager.add_app(pid, name, volume, raw_name=raw_name)
    sync_saved_apps()
    return jsonify(res)

@app.route('/api/apps/remove', methods=['POST'])
def remove_app():
    data = request.json
    pid = int(data.get('pid'))
    res = manager.remove_app(pid)
    sync_saved_apps()
    return jsonify(res)

@app.route('/api/apps/volume', methods=['POST'])
def set_app_volume():
    data = request.json
    pid = int(data.get('pid'))
    volume = float(data.get('volume', 1.0))
    res = manager.set_app_volume(pid, volume)
    sync_saved_apps()
    return jsonify(res)

@app.route('/api/apps/mute', methods=['POST'])
def set_app_mute():
    data = request.json
    pid = int(data.get('pid'))
    muted = bool(data.get('muted', False))
    res = manager.set_app_mute(pid, muted)
    sync_saved_apps()
    return jsonify(res)

@app.route('/api/apps/states', methods=['GET'])
def get_app_states():
    return jsonify(manager.get_app_states())

@app.route('/api/soundx/register', methods=['POST'])
def register_soundx():
    res = manager.register_soundx_device()
    return jsonify(res)

@app.route('/api/open_sound_control_panel', methods=['POST'])
def open_sound_control_panel():
    import subprocess
    try:
        subprocess.Popen(['control', 'mmsys.cpl', 'sounds'])
    except Exception as e:
        print(f"Error opening control panel: {e}")
    return jsonify({"status": "ok"})

@app.route('/api/routing/test_tone', methods=['POST'])
def test_routing_tone():
    data = request.json or {}
    out_id = data.get('output_id')
    res = manager.play_test_routing_tone(out_id)
    return jsonify(res)

@app.route('/api/routing/info', methods=['GET'])
def get_routing_info():
    info = manager.get_soundx_info()
    return jsonify(info)


# --- Guided VB-Cable Downloader & Installer ---
_vbcable_lock = threading.Lock()
_vbcable_state = {
    "stage": "idle",   # idle | downloading | extracting | waiting | uac_cancelled | fallback_browser | installed | error
    "progress": 0,
    "error": None
}


def _set_vbcable_state(stage, progress=None, error=None):
    with _vbcable_lock:
        _vbcable_state["stage"] = stage
        if progress is not None:
            _vbcable_state["progress"] = int(progress)
        _vbcable_state["error"] = error


def _resolve_vbcable_urls():
    import urllib.request
    import re
    urls = []
    try:
        req = urllib.request.Request(
            "https://vb-audio.com/Cable/",
            headers={"User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) SoundXRouter/1.0.4"}
        )
        with urllib.request.urlopen(req, timeout=5) as resp:
            html = resp.read().decode("utf-8", errors="ignore")
        for m in re.findall(r'https?://[^\s"\'<>]*VBCABLE_Driver_Pack\d*\.zip', html, flags=re.IGNORECASE):
            if m not in urls:
                urls.append(m)
    except Exception:
        pass
    for fb in (
        "https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack46.zip",
        "https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack45.zip",
    ):
        if fb not in urls:
            urls.append(fb)
    return urls


def _run_vbcable_install_worker():
    import urllib.request
    import zipfile
    import tempfile
    import platform
    import shutil
    import webbrowser

    work_dir = os.path.join(tempfile.gettempdir(), "SoundX_VBCable")
    zip_path = os.path.join(work_dir, "VBCABLE.zip")
    extract_dir = os.path.join(work_dir, "extracted")
    try:
        os.makedirs(work_dir, exist_ok=True)
        shutil.rmtree(extract_dir, ignore_errors=True)
        os.makedirs(extract_dir, exist_ok=True)

        downloaded = False
        last_err = None
        for url in _resolve_vbcable_urls():
            try:
                req = urllib.request.Request(
                    url,
                    headers={"User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) SoundXRouter/1.0.4"}
                )
                with urllib.request.urlopen(req, timeout=15) as resp, open(zip_path, "wb") as out_f:
                    total = int(resp.headers.get("Content-Length") or 0)
                    read_bytes = 0
                    while True:
                        chunk = resp.read(65536)
                        if not chunk:
                            break
                        out_f.write(chunk)
                        read_bytes += len(chunk)
                        if total > 0:
                            pct = 5 + int((read_bytes / total) * 80)
                            _set_vbcable_state("downloading", min(85, pct))
                if os.path.exists(zip_path) and os.path.getsize(zip_path) > 50000:
                    downloaded = True
                    break
            except Exception as ex:
                last_err = str(ex)

        if not downloaded:
            try:
                webbrowser.open("https://vb-audio.com/Cable/")
            except Exception:
                pass
            _set_vbcable_state("fallback_browser", 0, last_err or "Download failed")
            return

        _set_vbcable_state("extracting", 90)
        base_real = os.path.realpath(extract_dir)
        with zipfile.ZipFile(zip_path, "r") as zf:
            for member in zf.infolist():
                dest = os.path.realpath(os.path.join(extract_dir, member.filename))
                if os.path.commonpath([base_real, dest]) != base_real:
                    raise RuntimeError("Unsafe archive path detected")
            zf.extractall(extract_dir)

        is_64bit = platform.machine().endswith("64") or os.environ.get("PROCESSOR_ARCHITEW6432")
        preferred_names = ["VBCABLE_Setup_x64.exe", "VBCABLE_Setup.exe"] if is_64bit else ["VBCABLE_Setup.exe", "VBCABLE_Setup_x64.exe"]
        setup_exe = None
        for pname in preferred_names:
            for root_dir, _, files in os.walk(extract_dir):
                for fname in files:
                    if fname.lower() == pname.lower():
                        setup_exe = os.path.join(root_dir, fname)
                        break
                if setup_exe:
                    break
            if setup_exe:
                break

        if not setup_exe:
            try:
                webbrowser.open("https://vb-audio.com/Cable/")
            except Exception:
                pass
            _set_vbcable_state("fallback_browser", 0, "Setup executable not found inside archive")
            return

        rc = 0
        if sys.platform.startswith("win"):
            rc = int(ctypes.windll.shell32.ShellExecuteW(None, "runas", setup_exe, None, os.path.dirname(setup_exe), 1))
        if rc > 32:
            _set_vbcable_state("waiting", 100, None)
        else:
            _set_vbcable_state("uac_cancelled", 0, "Administrator elevation was cancelled")
    except Exception as e:
        _set_vbcable_state("error", 0, str(e))


@app.route('/api/vbcable/install', methods=['POST'])
def api_vbcable_install():
    with _vbcable_lock:
        stage = _vbcable_state["stage"]
        if stage in ("downloading", "extracting"):
            return jsonify(dict(_vbcable_state))
        _vbcable_state["stage"] = "downloading"
        _vbcable_state["progress"] = 5
        _vbcable_state["error"] = None
    threading.Thread(target=_run_vbcable_install_worker, daemon=True).start()
    with _vbcable_lock:
        return jsonify(dict(_vbcable_state))


@app.route('/api/vbcable/status', methods=['GET'])
def api_vbcable_status():
    info = manager.refresh_audio_devices()
    scan = info.get("scan", {})
    vbcable_installed = bool(scan.get("has_vbcable"))
    vbcable_in_registry = bool(scan.get("vbcable_in_registry"))
    with _vbcable_lock:
        if vbcable_installed:
            _vbcable_state["stage"] = "installed"
            _vbcable_state["progress"] = 100
            _vbcable_state["error"] = None
        state_copy = dict(_vbcable_state)
    return jsonify({
        "vbcable_installed": vbcable_installed,
        "vbcable_in_registry": vbcable_in_registry,
        "has_virtual_devices": bool(info.get("has_virtual_devices")),
        "install_state": state_copy,
        "soundx_info": info,
        "devices": manager.get_devices(),
        "host_apis": manager.get_host_apis(),
    })


@app.route('/api/mic/volume', methods=['POST'])
def set_mic_volume():
    data = request.json
    vol = float(data.get('volume', 100))
    res = manager.set_mic_volume(vol)
    save_config({"mic_volume": vol})
    return jsonify(res)

@app.route('/api/mic/mute', methods=['POST'])
def set_mic_mute():
    data = request.json
    muted = bool(data.get('muted', False))
    res = manager.set_mic_mute(muted)
    save_config({"mic_muted": muted})
    return jsonify(res)

@app.route('/api/monitor/set', methods=['POST'])
def set_monitor():
    data = request.json
    enabled = bool(data.get('enabled', False))
    dev_id = data.get('device_id')
    volume = float(data.get('volume', 100))
    res = manager.set_monitor(enabled, dev_id, volume)
    save_config({
        "monitor_enabled": enabled,
        "monitor_id": dev_id,
        "monitor_name": manager.get_device_name(dev_id) if dev_id is not None else None,
        "monitor_volume": volume
    })
    return jsonify(res)

@app.route('/api/open_folder')
def open_folder():
    if not os.path.exists(SOUNDS_DIR):
        os.makedirs(SOUNDS_DIR)
    os.startfile(SOUNDS_DIR)
    return jsonify({"status": "ok"})

@app.route('/api/preview/start', methods=['POST'])
def preview_start():
    data = request.json
    sound = data.get('sound')
    if not sound:
        return jsonify({"status": "error", "message": "No sound specified"}), 400
    output_id = data.get('output_id')
    path = os.path.join(SOUNDS_DIR, sound)
    result = manager.start_preview(path, int(output_id) if output_id is not None else None)
    return jsonify(result)

@app.route('/api/preview/stop', methods=['POST'])
def preview_stop():
    return jsonify(manager.stop_preview())

@app.route('/api/play_effect', methods=['POST'])
def play_effect():
    data = request.json
    sound_name = data.get('sound')
    volume = float(data.get('volume', 1.0))
    
    if not sound_name:
        return jsonify({"status": "error", "message": "No sound specified"}), 400
        
    sound_path = os.path.join(SOUNDS_DIR, sound_name)
    res = manager.play_effect(sound_path, volume)
    return jsonify(res)

@app.route('/api/status', methods=['GET'])
def get_engine_status():
    return jsonify({
        "status": manager.get_status(),
        "is_running": manager.get_status() == "running"
    })

@app.route('/api/meters')
def get_meters():
    levels = manager.get_levels()
    levels["is_running"] = manager.get_status() == "running"
    return jsonify(levels)

@app.route('/api/presets', methods=['GET'])
def list_presets():
    return jsonify(load_presets())

@app.route('/api/presets/save', methods=['POST'])
def save_preset():
    data = request.json
    if not data.get('name'):
        return jsonify({"status": "error", "message": "Preset name required"}), 400
    presets = load_presets()
    presets = [p for p in presets if p.get('name') != data['name']]
    presets.append(data)
    save_presets(presets)
    return jsonify({"status": "saved"})

@app.route('/api/presets/load', methods=['POST'])
def load_preset():
    data = request.json
    name = data.get('name')
    presets = load_presets()
    for preset in presets:
        if preset.get('name') == name:
            return jsonify({"status": "ok", "preset": preset})
    return jsonify({"status": "error", "message": "Preset not found"}), 404

# --- Hotkey Manager ---
from hotkey_manager import HotkeyManager
BINDINGS_FILE = os.path.join(os.getcwd(), "keybinds.json")

def on_hotkey_triggered(sound_name):
    # Run in a separate thread to avoid blocking the keyboard hook
    def run():
        path = os.path.join(SOUNDS_DIR, sound_name)
        manager.play_effect(path)
    threading.Thread(target=run).start()

hotkey_manager = HotkeyManager(BINDINGS_FILE, on_hotkey_triggered)

@app.route('/api/bindings', methods=['GET'])
def get_bindings():
    return jsonify(hotkey_manager.get_bindings())

@app.route('/api/bindings/set', methods=['POST'])
def set_binding():
    data = request.json
    key = data.get('key')
    sound = data.get('sound')
    if not key or not sound:
        return jsonify({"status": "error"}), 400
    
    # Clear previous binding for this sound if we want 1-to-1? 
    # User might want multiple keys for same sound, but let's keep it simple.
    # The frontend logic implies 1 key per sound visually.
    hotkey_manager.clear_sound_binding(sound)
    hotkey_manager.set_binding(key, sound)
    return jsonify({"status": "ok"})

@app.route('/api/bindings/remove', methods=['POST'])
def remove_binding():
    data = request.json
    key = data.get('key')
    if key:
        hotkey_manager.remove_binding(key)
    return jsonify({"status": "ok"})

# --- Thread-Safe Signal Emitter ---
class SignalEmitter(QObject):
    minimize_signal = pyqtSignal()
    close_signal = pyqtSignal()
    move_signal = pyqtSignal(int, int)

emitter = SignalEmitter()

@app.route('/api/window/minimize', methods=['POST'])
def window_minimize():
    emitter.minimize_signal.emit()
    return jsonify({"status": "ok"})

@app.route('/api/window/close', methods=['POST'])
def window_close():
    emitter.close_signal.emit()
    return jsonify({"status": "ok"})

@app.route('/api/window/move', methods=['POST'])
def window_move():
    data = request.json
    dx = int(data['dx'])
    dy = int(data['dy'])
    emitter.move_signal.emit(dx, dy)
    return jsonify({"status": "ok"})

def start_flask():
    app.run(host='127.0.0.1', port=5000, debug=False, use_reloader=False)

# --- Custom WebEnginePage for Console Logging ---
class WebEnginePage(QWebEnginePage):
    def javaScriptConsoleMessage(self, level, message, lineNumber, sourceID):
        pass # print(f"JS Console: {message} (Line {lineNumber})")

# --- PyQt5 Custom Window ---
class ModernWindow(QMainWindow):
    def __init__(self):
        super().__init__()

        # Connect signals for thread safety
        emitter.minimize_signal.connect(self.showMinimized)
        emitter.close_signal.connect(self.close)
        emitter.move_signal.connect(self.move_window)
        
        self.setWindowFlags(Qt.FramelessWindowHint)
        self.setAttribute(Qt.WA_TranslucentBackground)
        self.setWindowTitle("SoundX Router")
        self.resize(1180, 760)

        if os.path.exists(APP_ICON_PATH):
            self.setWindowIcon(QIcon(APP_ICON_PATH))
        
        # Central Widget
        self.central_widget = QWidget()
        self.central_widget.setStyleSheet("background: transparent;")
        self.setCentralWidget(self.central_widget)
        
        # Layout
        self.layout = QVBoxLayout(self.central_widget)
        self.layout.setContentsMargins(0, 0, 0, 0)
        
        # Web View
        self.browser = QWebEngineView()
        self.browser.setPage(WebEnginePage(self.browser)) # Set custom page for logging
        self.browser.page().setBackgroundColor(Qt.transparent)
        
        self.browser.setUrl(QUrl("http://127.0.0.1:5000"))
        self.layout.addWidget(self.browser)

    def move_window(self, dx, dy):
        new_pos = self.pos() + QPoint(dx, dy)
        self.move(new_pos)

# --- Main Execution ---
if __name__ == '__main__':
    # Start Flask in a separate thread
    flask_thread = threading.Thread(target=start_flask)
    flask_thread.daemon = True
    flask_thread.start()

    # Start PyQt App
    app_qt = QApplication(sys.argv)
    if os.path.exists(APP_ICON_PATH):
        app_qt.setWindowIcon(QIcon(APP_ICON_PATH))
    window = ModernWindow()
    window.show()
    
    sys.exit(app_qt.exec_())
