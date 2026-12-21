// Fine strands share a changing amplitude envelope to form the header artwork.
export function Wave() {
  return (
    <svg
      aria-hidden="true"
      className="wave"
      viewBox="0 0 550 140"
      preserveAspectRatio="none"
    >
      <defs>
        <linearGradient id="copper">
          <stop stopColor="#fd7641" stopOpacity="0" />
          <stop offset=".45" stopColor="#f65c21" />
          <stop offset=".77" stopColor="#ffa266" />
          <stop offset="1" stopColor="#ff6829" />
        </linearGradient>
      </defs>
      {Array.from({ length: 34 }, (_, i) => {
        const t = i / 33;
        return (
          <path
            key={i}
            stroke="url(#copper)"
            strokeWidth=".85"
            opacity={0.35 + t * 0.42}
            fill="none"
            d={`M0 76 C110 ${75 - t * 18} 125 ${115 - 96 * t} 208 ${70 + t * 12} S302 ${-32 + t * 198} 377 ${73 - 12 * t} S466 ${142 - t * 190} 560 ${37 + t * 83}`}
          />
        );
      })}
    </svg>
  );
}
