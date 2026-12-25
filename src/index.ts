export type Dimension = "anxiety" | "avoidance";
export type AttachmentStyle = "secure" | "anxious" | "avoidant" | "fearful-avoidant";

export interface QuizItem {
  /** Position in the quiz, 1 to 24. */
  id: number;
  text: string;
  dimension: Dimension;
  /** True if agreeing lowers the dimension score. */
  reversed: boolean;
}

export interface QuizResult {
  style: AttachmentStyle;
  /** Mean anxiety score, 1 (low) to 5 (high), rounded to 2 decimals. */
  anxiety: number;
  /** Mean avoidance score, 1 (low) to 5 (high), rounded to 2 decimals. */
  avoidance: number;
  explanation: string;
  note: string;
}

/** Labels for answers 1 to 5, in order. */
export const SCALE = [
  "strongly disagree",
  "disagree",
  "neither agree nor disagree",
  "agree",
  "strongly agree",
] as const;

export const NOTE =
  "This is not a diagnosis. It is a self-reflection quiz with our own unvalidated questions, " +
  "and the result can change with time, mood and relationship.";

const item = (id: number, dimension: Dimension, reversed: boolean, text: string): QuizItem =>
  Object.freeze({ id, text, dimension, reversed });

/** The quiz: 12 anxiety and 12 avoidance items, 4 of each reversed. */
export const QUIZ_ITEMS: readonly QuizItem[] = Object.freeze([
  item(1, "anxiety", false, "When a reply takes longer than usual, my mind starts writing sad endings."),
  item(2, "avoidance", false, "When a talk turns to feelings, I look for a way to change the subject."),
  item(3, "anxiety", true, "A quiet evening apart is just a quiet evening to me, not a warning sign."),
  item(4, "avoidance", false, "After an especially close weekend, I feel an urge to put some space between us."),
  item(5, "anxiety", false, "A small change in a loved one's tone can stay with me for the whole day."),
  item(6, "avoidance", true, "When I get good news, I enjoy telling someone close to me right away."),
  item(7, "anxiety", false, "If plans get cancelled, my first guess is that I did something wrong."),
  item(8, "avoidance", false, "When I am having a hard time, the people close to me usually find out long afterwards."),
  item(9, "anxiety", false, "I reread old messages to check whether things still feel the same between us."),
  item(10, "avoidance", false, "Being asked \"what's on your mind?\" makes me want to close the door."),
  item(11, "anxiety", true, 'I can hear "I need some time to myself" without taking it personally.'),
  item(12, "avoidance", true, "Letting someone I love see me cry feels natural."),
  item(13, "anxiety", false, "After an argument, I can't settle into anything else until I hear that we are okay."),
  item(14, "avoidance", false, "When someone starts to count on me emotionally, I feel boxed in."),
  item(15, "anxiety", false, "I say yes to things I don't want so that nobody has a reason to drift away."),
  item(16, "avoidance", false, "Talking about a shared future makes me start looking for the exits."),
  item(17, "anxiety", true, "When we disagree, I still trust that the relationship will be there tomorrow."),
  item(18, "avoidance", true, "Leaning on someone for a while does not make me feel weak."),
  item(19, "anxiety", false, "When someone I love has a great time without me, I start to feel replaceable."),
  item(20, "avoidance", false, "There are parts of my life I keep to myself, and I don't mention that I do."),
  item(21, "anxiety", false, "Soon after a lovely moment together, I catch myself looking for signs that it won't last."),
  item(22, "avoidance", false, "If a problem is weighing on me, I would sooner struggle alone than ask someone close for help."),
  item(23, "anxiety", true, "I can go through a busy week with little contact and still feel sure of my place in someone's life."),
  item(24, "avoidance", true, 'I can say "I missed you" without feeling exposed.'),
]);

const EXPLANATIONS: Record<AttachmentStyle, string> = {
  secure:
    "Your answers lean towards feeling at ease with closeness and fairly sure of the people you love. " +
    "Distance or disagreement probably does not shake that for long.",
  anxious:
    "Your answers lean towards welcoming closeness while worrying about losing it. " +
    "Silence or small changes may feel bigger to you than they were meant to be.",
  avoidant:
    "Your answers lean towards protecting your independence and handling feelings alone. " +
    "You may not worry much about being left, but a lot of closeness can feel like pressure.",
  "fearful-avoidant":
    "Your answers lean both ways: worrying about losing people and pulling back when they come close. " +
    "Wanting connection and guarding against it at the same time can be tiring.",
};

function styleOf(anxious: boolean, avoidant: boolean): AttachmentStyle {
  if (anxious) return avoidant ? "fearful-avoidant" : "anxious";
  return avoidant ? "avoidant" : "secure";
}

/**
 * Score a completed quiz.
 * @param answers 24 whole numbers from 1 to 5, in the order of QUIZ_ITEMS.
 */
export function scoreQuiz(answers: readonly number[]): QuizResult {
  if (!Array.isArray(answers) || answers.length !== QUIZ_ITEMS.length) {
    const got = Array.isArray(answers) ? `${answers.length}` : typeof answers;
    throw new TypeError(`answers must be a list of ${QUIZ_ITEMS.length} numbers, got ${got}`);
  }

  const totals = { anxiety: 0, avoidance: 0 };
  QUIZ_ITEMS.forEach(({ id, dimension, reversed }, i) => {
    const answer = answers[i];
    if (!Number.isInteger(answer) || answer < 1 || answer > 5) {
      throw new RangeError(`answer ${id} must be a whole number from 1 to 5, got ${String(answer)}`);
    }
    totals[dimension] += reversed ? 6 - answer : answer;
  });

  // A dimension counts as high only when its mean is above the scale midpoint, 3.
  const perDimension = QUIZ_ITEMS.length / 2;
  const anxiety = totals.anxiety / perDimension;
  const avoidance = totals.avoidance / perDimension;
  const style = styleOf(anxiety > 3, avoidance > 3);

  return {
    style,
    anxiety: Math.round(anxiety * 100) / 100,
    avoidance: Math.round(avoidance * 100) / 100,
    explanation: EXPLANATIONS[style],
    note: NOTE,
  };
}
