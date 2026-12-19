import { useEffect, useState, type FormEvent } from "react";
import type { ScanRequest } from "../types";

const PRESETS = [
  { label: "Courants", ports: "21,22,23,25,53,80,110,143,443,445,3306,3389,5432,8080" },
  { label: "1-1024", ports: "1-1024" },
  { label: "Tous", ports: "1-65535" },
];

interface Props {
  running: boolean;
  onSubmit: (request: ScanRequest) => void;
}

function useElapsed(running: boolean) {
  const [seconds, setSeconds] = useState(0);

  useEffect(() => {
    if (!running) {
      return;
    }
    setSeconds(0);
    const id = window.setInterval(() => setSeconds((s) => s + 1), 1000);
    return () => window.clearInterval(id);
  }, [running]);

  return seconds;
}

export default function ScanForm({ running, onSubmit }: Props) {
  const [host, setHost] = useState("127.0.0.1");
  const [ports, setPorts] = useState("1-1024");
  const [threads, setThreads] = useState(200);
  const [timeoutMs, setTimeoutMs] = useState(1000);
  const [banner, setBanner] = useState(false);
  const elapsed = useElapsed(running);

  const handleSubmit = (event: FormEvent) => {
    event.preventDefault();
    onSubmit({ host: host.trim(), ports: ports.trim(), threads, timeout: timeoutMs, banner });
  };

  return (
    <form className="card form" onSubmit={handleSubmit}>
      <div className="field field-wide">
        <label htmlFor="host">
          <i className="bi bi-globe2" aria-hidden="true" />
          Hôte
        </label>
        <input
          id="host"
          type="text"
          value={host}
          onChange={(e) => setHost(e.target.value)}
          placeholder="127.0.0.1, redfoxou.dev ou https://redfoxou.dev"
          autoComplete="off"
          spellCheck={false}
        />
      </div>

      <div className="field field-wide">
        <label htmlFor="ports">
          <i className="bi bi-list-ul" aria-hidden="true" />
          Ports
        </label>
        <input
          id="ports"
          type="text"
          value={ports}
          onChange={(e) => setPorts(e.target.value)}
          placeholder="80, 1-1024, 22,80,8000-8100"
          autoComplete="off"
          spellCheck={false}
        />
        <div className="chips">
          {PRESETS.map((preset) => (
            <button
              key={preset.label}
              type="button"
              className="chip"
              aria-pressed={ports === preset.ports}
              onClick={() => setPorts(preset.ports)}
            >
              {preset.label}
            </button>
          ))}
        </div>
      </div>

      <div className="field">
        <label htmlFor="threads">
          <i className="bi bi-diagram-3" aria-hidden="true" />
          Threads
        </label>
        <input
          id="threads"
          type="number"
          min={1}
          max={5000}
          value={threads}
          onChange={(e) => setThreads(Number(e.target.value))}
        />
      </div>

      <div className="field">
        <label htmlFor="timeout">
          <i className="bi bi-stopwatch" aria-hidden="true" />
          Délai (ms)
        </label>
        <input
          id="timeout"
          type="number"
          min={1}
          max={60000}
          value={timeoutMs}
          onChange={(e) => setTimeoutMs(Number(e.target.value))}
        />
      </div>

      <label className="toggle" htmlFor="banner">
        <input
          id="banner"
          type="checkbox"
          checked={banner}
          onChange={(e) => setBanner(e.target.checked)}
        />
        <i className="bi bi-tag" aria-hidden="true" />
        Bannière
      </label>

      <button type="submit" className="primary" disabled={running || host.trim() === ""}>
        {running ? (
          <>
            <i className="bi bi-arrow-repeat spin" aria-hidden="true" />
            Scan en cours ({elapsed} s)
          </>
        ) : (
          <>
            <i className="bi bi-play-fill" aria-hidden="true" />
            Lancer le scan
          </>
        )}
      </button>
    </form>
  );
}
