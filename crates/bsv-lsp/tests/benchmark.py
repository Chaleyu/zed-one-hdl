"""Run with python3 tests/benchmark.py after cargo build. Timings include JSON-RPC."""
import math
import time
from smoke import Client

try:
    import resource
except ImportError:
    resource = None


def run(count):
    client = Client()
    try:
        client.wait(client.send("initialize", {"processId": None, "capabilities": {}}))
        client.send("initialized", {}, request=False)
        for i in range(count):
            uri = f"file:///bench{i}.bsv"
            source = f"package P{i};\n" + "// sample line\n" * 500 + "endpackage"
            client.send("textDocument/didOpen", {"textDocument": {
                "uri": uri, "version": 1, "languageId": "bsv", "text": source}}, request=False)
            while client.read().get("method") != "textDocument/publishDiagnostics":
                pass
        for method in ("completion", "definition"):
            samples = []
            for _ in range(51):
                start = time.perf_counter_ns()
                result = client.wait(client.send("textDocument/" + method, {
                    "textDocument": {"uri": uri}, "position": {"line": 0, "character": 9}}))
                assert result.get("result"), result
                samples.append((time.perf_counter_ns() - start) / 1e6)
            p95 = sorted(samples[1:])[math.ceil(0.95 * 50) - 1]
            print(f"{count} files {method} p95 {p95:.3f} ms")
    finally:
        client.close()
        client.proc.wait()
    if resource:
        print("child high-water RSS (native units)", resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)


if __name__ == "__main__":
    for files in (1, 10, 50):
        run(files)
