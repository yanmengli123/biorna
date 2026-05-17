import type { Config } from "tailwindcss";

const config: Config = {
  darkMode: "class",
  content: [
    "./src/pages/**/*.{js,ts,jsx,tsx,mdx}",
    "./src/components/**/*.{js,ts,jsx,tsx,mdx}",
    "./src/app/**/*.{js,ts,jsx,tsx,mdx}",
  ],
  theme: {
    extend: {
      colors: {
        border: "#2a2a3a",
        background: "#0a0a0f",
        foreground: "#e0e0e8",
        card: {
          DEFAULT: "#12121a",
          foreground: "#e0e0e8",
        },
        primary: {
          DEFAULT: "#22d3a7",
          foreground: "#0a0a0f",
        },
        secondary: {
          DEFAULT: "#4a3aff",
          foreground: "#e0e0e8",
        },
        destructive: {
          DEFAULT: "#ff4757",
          foreground: "#e0e0e8",
        },
        muted: {
          DEFAULT: "#1a1a26",
          foreground: "#8a8aa0",
        },
        accent: {
          DEFAULT: "#2a2a3a",
          foreground: "#e0e0e8",
        },
      },
      borderRadius: {
        lg: "12px",
        md: "8px",
        sm: "4px",
      },
      fontFamily: {
        sans: ["Noto Sans SC", "sans-serif"],
        mono: ["JetBrains Mono", "monospace"],
      },
      keyframes: {
        "fade-in-up": {
          "0%": {
            opacity: "0",
            transform: "translateY(10px)",
          },
          "100%": {
            opacity: "1",
            transform: "translateY(0)",
          },
        },
        pulse: {
          "0%, 100%": {
            opacity: "1",
          },
          "50%": {
            opacity: "0.5",
          },
        },
      },
      animation: {
        "fade-in-up": "fade-in-up 0.3s ease-out",
        pulse: "pulse 2s infinite",
      },
    },
  },
  plugins: [require("tailwindcss-animate")],
};

export default config;
