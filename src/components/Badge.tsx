export function Badge({ color }: { color: string }) {
  return (
    <svg className="badge" viewBox="0 0 12 12" aria-hidden="true">
      <circle cx="6" cy="6" r="6" fill={color} />
    </svg>
  );
}
