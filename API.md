# NOVA Island · IPC v1

The panel listens on `$XDG_RUNTIME_DIR/nova-island.sock` (Unix stream, 0600). It checks peer UID. Any local process with your UID can control your panel. Do not forward this socket. No TCP listener, shell evaluation, plugin loading or credentials are required.

Send one UTF-8 JSON object and LF, then read until EOF. Limit 8192 bytes including LF. Finish writing within 2 seconds. Response is `ok` for a valid request submitted to the event queue, `invalid` for invalid input, or a status JSON object. Delivery is best effort. Disabled modules ignore events, and excess work can be dropped. Status omits titles and message text.

```sh
nova-island --status
nova-island --toggle
nova-island --settings
nova-island --send '{"type":"timer","seconds":420,"label":"Tea"}'
nova-island --send '{"type":"activity","id":"codex-1","label":"Reviewing tests"}'
nova-island --send '{"type":"activity","id":"codex-1","label":"Review complete","done":true}'
nova-island --send '{"type":"download","id":"d1","label":"dataset","progress":42,"bytes_sec":8388608,"eta":35}'
nova-island --send '{"type":"download","id":"d1","label":"dataset","done":true}'
nova-island --send '{"type":"game","active":true,"fullscreen":true}'
nova-island --send '{"type":"game","active":false}'
```

- `toggle`, `settings`, `status`, `quit` have no arguments.
- `timer` requires seconds (integer 1…604800) and label (≤128 bytes). Limit 32 concurrent timers. Use the UI for stopwatch, pause and removal. Timers are in-memory and include suspend time.
- `activity` and `download` require id (1…96 bytes) and label (≤512 bytes). Reusing an ID replaces the entire item. Up to 64 per type. Optional integer progress 0…100, boolean done. Downloads accept optional unsigned bytes_sec and eta in seconds. Omit unknown measurements. Send done explicitly to remove an entry, including on failure. Put the result in label. No automatic expiry.
- `game` requires active. Optional fullscreen and fps (0…10000). Send real FPS from your integration only. Reset active on exit. GameMode and the optional KWin script are additional sources.

## Agent wrapper

Use a lifecycle hook or a wrapper. This example exposes only the command name and exit status. Save as nova-run, make executable, then run `nova-run codex exec ...` or `nova-run ollama run ...`. The client must be in PATH.

```python
#!/usr/bin/env python3
import json, os, subprocess, sys
def event(label, done):
    try:
        subprocess.run(["nova-island", "--send", json.dumps(dict(
            type="activity", id=f"job-{os.getpid()}", label=label, done=done))],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=3)
    except (OSError, subprocess.TimeoutExpired):
        pass
name = os.path.basename(sys.argv[1])
event(name, False)
rc = 1
try:
    rc = subprocess.call(sys.argv[1:])
finally:
    event(f"{name} · exit {rc}", True)
sys.exit(rc)
```

## KDE

Optional KWin script calls session D-Bus service and interface `org.novaisland.Panel`, object `/Panel`, method `WindowState(bb)` with active window fullscreen and Steam class flags. No window titles are sent. The script runs only if installed and enabled. A focus or fullscreen change synchronizes its state.
