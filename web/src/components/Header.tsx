import type { Theme } from "../hooks/useTheme";

interface Props {
  theme: Theme;
  onToggleTheme: () => void;
}

export default function Header({ theme, onToggleTheme }: Props) {
  const label = theme === "dark" ? "Thème clair" : "Thème sombre";

  return (
    <header className="header">
      <div className="brand">
        <i className="bi bi-hdd-network" aria-hidden="true" />
        <h1>Port Scanner</h1>
      </div>
      <button
        type="button"
        className="icon-button"
        onClick={onToggleTheme}
        aria-label={label}
        title={label}
      >
        <i className={`bi ${theme === "dark" ? "bi-sun" : "bi-moon-stars"}`} aria-hidden="true" />
      </button>
    </header>
  );
}
