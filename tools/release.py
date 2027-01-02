"""Build the standalone Windows x64 release and its source archive. Python 3.11+."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "dist"
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))["workspace"]["package"]["version"]


def build():
    env = os.environ.copy()
    env.pop("WINKIK_EXPLORER", None)
    if not shutil.which("rc.exe"):
        kits = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits/10/bin"
        choices = sorted(kits.glob("10.*/x64/rc.exe"), key=lambda p: tuple(map(int, p.parents[1].name.split("."))))
        if not choices:
            raise SystemExit("Windows SDK rc.exe is required")
        env["PATH"] = str(choices[-1].parent) + os.pathsep + env["PATH"]

    def cargo(*args):
        return subprocess.check_output(["cargo", *args, "--locked"], cwd=ROOT, env=env)

    metadata = json.loads(cargo("metadata", "--format-version=1", "--no-deps"))
    target = Path(metadata["target_directory"]) / "release"
    if env.get("CARGO_BUILD_TARGET") or b"host: x86_64-pc-windows-msvc" not in subprocess.check_output(["rustc", "-vV"]):
        raise SystemExit("Run on x86_64-pc-windows-msvc without CARGO_BUILD_TARGET")
    cargo("build", "--release", "-p", "winkik-explorer")
    explorer = target / "winkik-explorer.exe"
    env["WINKIK_EXPLORER"] = str(explorer)
    cargo("build", "--release", "-p", "winkik-shell")
    shell = target / "winkik-shell.exe"
    if subprocess.check_output([shell, "--version"], timeout=20).strip() != f"WinKIK {VERSION}".encode():
        raise SystemExit("Unexpected shell version")
    if explorer.read_bytes() not in shell.read_bytes():
        raise SystemExit("Explorer missing from the release")
    return shell


def archive(path):
    # Include current working tree edits, never local profiles, build output or arbitrary untracked files.
    tracked = subprocess.check_output(["git", "ls-files", "-z", "--cached"], cwd=ROOT)
    files = set(tracked.decode().split("\0")) - {""}
    if not {"Cargo.toml", "Cargo.lock", "LICENSE", "README.md"} <= files:
        raise SystemExit("Run the release script in the WinKIK Git checkout")
    files.add("tools/release.py")
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as out:
        for name in sorted(files):
            source = ROOT / name
            if name.split("/")[0] in {"target", "dist", "github-local", ".git"} or not source.is_file():
                continue
            if not source.resolve().is_relative_to(ROOT):
                raise SystemExit(f"Unexpected external file: {name}")
            out.write(source, f"WinKIK-{VERSION}/{name}")


def main():
    shell = build()
    DIST.mkdir(exist_ok=True)
    exe = DIST / "WinKIK.exe"
    source = DIST / f"WinKIK-{VERSION}-source.zip"
    archive(source)
    shutil.copyfile(shell, exe)
    with (DIST / "SHA-256.txt").open("w", encoding="ascii", newline="\n") as sums:
        for path in (exe, source):
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            print(f"{digest}  {path.name}", file=sums)
    notes = DIST / f"Release-{VERSION}.md"
    if not notes.exists():
        notes.write_text(f"# WinKIK {VERSION} · Windows 11 x64\n\n## Изменения\n\n", encoding="utf-8")
    print(f"WinKIK {VERSION} -> {DIST}")


if __name__ == "__main__":
    main()
