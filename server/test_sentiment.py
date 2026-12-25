import pytest

from sentiment import SentimentProcessor


@pytest.fixture(scope="module")
def processor():
    return SentimentProcessor()


def test_empty_text_is_neutral(processor):
    assert processor.analyze("") == 0.0
    assert processor.analyze("   ") == 0.0


def test_sentiment_signs_are_directionally_correct(processor):
    positive = processor.analyze("Strong earnings beat expectations. Guidance raised.")
    negative = processor.analyze("Severe earnings miss. Guidance cut sharply.")
    neutral = processor.analyze("The company held its annual general meeting.")

    assert positive > 0
    assert negative < 0
    assert -1.0 <= neutral <= 1.0


def test_label_thresholds_are_explicit(processor):
    assert processor.label(0.2) == "positive"
    assert processor.label(-0.2) == "negative"
    assert processor.label(0.0) == "neutral"
