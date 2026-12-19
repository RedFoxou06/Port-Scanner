import { useState } from "react";
import type { ScanReport } from "../types";

interface Props {
  report: ScanReport;
}

export default function ResultsTable({ report }: Props) {
  const [copied, setCopied] = useState(false);
  const hasBanner = report.open.some((result) => result.banner);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(JSON.stringify(report, null, 2));
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    } catch {}
  };

  return (
    <section className="card results">
      <div className="results-header">
        <h2>Résultats</h2>
        <button type="button" className="ghost" onClick={copy}>
          <i className={`bi ${copied ? "bi-clipboard-check" : "bi-clipboard"}`} aria-hidden="true" />
          {copied ? "Copié" : "Copier en JSON"}
        </button>
      </div>

      {report.open.length === 0 ? (
        <div className="empty">
          <i className="bi bi-inbox" aria-hidden="true" />
          Aucun port ouvert
        </div>
      ) : (
        <table>
          <thead>
            <tr>
              <th>Port</th>
              <th>Service</th>
              {hasBanner && <th>Bannière</th>}
            </tr>
          </thead>
          <tbody>
            {report.open.map((result) => (
              <tr key={result.port}>
                <td className="mono">{result.port}/tcp</td>
                <td>{result.service ?? "-"}</td>
                {hasBanner && (
                  <td className="mono banner" title={result.banner ?? undefined}>
                    {result.banner ?? ""}
                  </td>
                )}
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}
