interface PillSwitchProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
}

export function PillSwitch({ checked, onChange, disabled }: PillSwitchProps) {
  return (
    <label className="switch">
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        disabled={disabled}
      />
      <span className="switch-slider" />
    </label>
  );
}

interface ToggleRowProps {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  description?: string;
}

export function ToggleRow({ label, checked, onChange, disabled, description }: ToggleRowProps) {
  return (
    <div className="setting-row">
      <span className="setting-label">{label}</span>
      <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
        <PillSwitch checked={checked} onChange={onChange} disabled={disabled} />
        {description && (
          <span style={{ fontSize: 12, color: "var(--text-secondary)" }}>
            {description}
          </span>
        )}
      </div>
    </div>
  );
}