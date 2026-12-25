use crate::{Dimension, QuizItem};

const fn item(id: u8, dimension: Dimension, reversed: bool, text: &'static str) -> QuizItem {
    QuizItem {
        id,
        text,
        dimension,
        reversed,
    }
}

/// The quiz: 12 anxiety and 12 avoidance items, 4 of each reversed.
pub static QUIZ_ITEMS: [QuizItem; 24] = [
    item(1, Dimension::Anxiety, false, "When a reply takes longer than usual, my mind starts writing sad endings."),
    item(2, Dimension::Avoidance, false, "When a talk turns to feelings, I look for a way to change the subject."),
    item(3, Dimension::Anxiety, true, "A quiet evening apart is just a quiet evening to me, not a warning sign."),
    item(4, Dimension::Avoidance, false, "After an especially close weekend, I feel an urge to put some space between us."),
    item(5, Dimension::Anxiety, false, "A small change in a loved one's tone can stay with me for the whole day."),
    item(6, Dimension::Avoidance, true, "When I get good news, I enjoy telling someone close to me right away."),
    item(7, Dimension::Anxiety, false, "If plans get cancelled, my first guess is that I did something wrong."),
    item(8, Dimension::Avoidance, false, "When I am having a hard time, the people close to me usually find out long afterwards."),
    item(9, Dimension::Anxiety, false, "I reread old messages to check whether things still feel the same between us."),
    item(10, Dimension::Avoidance, false, "Being asked \"what's on your mind?\" makes me want to close the door."),
    item(11, Dimension::Anxiety, true, "I can hear \"I need some time to myself\" without taking it personally."),
    item(12, Dimension::Avoidance, true, "Letting someone I love see me cry feels natural."),
    item(13, Dimension::Anxiety, false, "After an argument, I can't settle into anything else until I hear that we are okay."),
    item(14, Dimension::Avoidance, false, "When someone starts to count on me emotionally, I feel boxed in."),
    item(15, Dimension::Anxiety, false, "I say yes to things I don't want so that nobody has a reason to drift away."),
    item(16, Dimension::Avoidance, false, "Talking about a shared future makes me start looking for the exits."),
    item(17, Dimension::Anxiety, true, "When we disagree, I still trust that the relationship will be there tomorrow."),
    item(18, Dimension::Avoidance, true, "Leaning on someone for a while does not make me feel weak."),
    item(19, Dimension::Anxiety, false, "When someone I love has a great time without me, I start to feel replaceable."),
    item(20, Dimension::Avoidance, false, "There are parts of my life I keep to myself, and I don't mention that I do."),
    item(21, Dimension::Anxiety, false, "Soon after a lovely moment together, I catch myself looking for signs that it won't last."),
    item(22, Dimension::Avoidance, false, "If a problem is weighing on me, I would sooner struggle alone than ask someone close for help."),
    item(23, Dimension::Anxiety, true, "I can go through a busy week with little contact and still feel sure of my place in someone's life."),
    item(24, Dimension::Avoidance, true, "I can say \"I missed you\" without feeling exposed."),
];
