"""Small, deterministic headline sentiment scoring using VADER only."""

from __future__ import annotations

from vaderSentiment.vaderSentiment import SentimentIntensityAnalyzer


class SentimentProcessor:
    """Score short text on VADER's -1.0 to +1.0 compound scale."""

    def __init__(self) -> None:
        self._analyzer = SentimentIntensityAnalyzer()

    def analyze(self, text: str) -> float:
        if not isinstance(text, str) or not text.strip():
            return 0.0
        clean = "".join(char for char in text if char.isprintable()).strip()
        if not clean:
            return 0.0
        return float(self._analyzer.polarity_scores(clean)["compound"])

    @staticmethod
    def label(score: float) -> str:
        if score >= 0.05:
            return "positive"
        if score <= -0.05:
            return "negative"
        return "neutral"
