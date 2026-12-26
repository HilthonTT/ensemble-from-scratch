use std::{cmp::Ordering, collections::BinaryHeap};

struct Entry<E> {
    time: f64,
    /// Events at the same time happen in the order they were planned.
    order: u64,
    event: E,
}

impl<E> Ord for Entry<E> {
    /// The earliest event is the greatest, as the heap gives back the greatest first.
    fn cmp(&self, other: &Self) -> Ordering {
        (other.time.total_cmp(&self.time)).then(other.order.cmp(&self.order))
    }
}

impl<E> PartialOrd for Entry<E> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<E> PartialEq for Entry<E> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<E> Eq for Entry<E> {}

/// Everything that is planned to happen, soonest first.
pub struct Queue<E> {
    heap: BinaryHeap<Entry<E>>,
    planned: u64,
}

impl<E> Default for Queue<E> {
    fn default() -> Self {
        Queue {
            heap: BinaryHeap::new(),
            planned: 0,
        }
    }
}

impl<E> Queue<E> {
    pub fn plan(&mut self, time: f64, event: E) {
        self.planned += 1;
        self.heap.push(Entry {
            time,
            order: self.planned,
            event,
        });
    }

    /// The next event, if it happens no later than `until`.
    pub fn next_before(&mut self, until: f64) -> Option<(f64, E)> {
        if self.heap.peek()?.time > until {
            return None;
        }
        self.heap.pop().map(|entry| (entry.time, entry.event))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_come_in_order_of_time_then_of_planning() {
        let mut queue = Queue::default();
        for (time, name) in [(2.0, 'c'), (1.0, 'a'), (1.0, 'b'), (9.0, 'd')] {
            queue.plan(time, name);
        }
        let names: String =
            std::iter::from_fn(|| queue.next_before(5.0).map(|(_, name)| name)).collect();
        assert_eq!(names, "abc");
    }
}
