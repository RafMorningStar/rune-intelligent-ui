use serde::Deserialize;

pub(super) const TREE_SLOTS: usize = 31;

/// A finite ordered numeric tree. Slots use heap indices and absent children are `null`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Tree {
    tree: Vec<Option<f64>>,
}

impl Tree {
    pub fn slots(&self) -> &[Option<f64>] {
        &self.tree
    }

    fn at(&self, index: usize) -> Option<f64> {
        self.tree.get(index).copied().flatten()
    }

    pub(super) fn valid(&self) -> bool {
        if self.tree.len() > TREE_SLOTS {
            return false;
        }
        self.tree
            .iter()
            .enumerate()
            .all(|(index, value)| match value {
                None => true,
                Some(value) => value.is_finite() && self.search_slot(*value, |_| {}) == index,
            })
    }

    pub fn search(&self, target: f64) -> Vec<usize> {
        let mut path = Vec::with_capacity(5);
        self.search_slot(target, |index| path.push(index));
        path
    }

    fn search_slot(&self, target: f64, mut visit: impl FnMut(usize)) -> usize {
        let mut index = 0;
        while let Some(value) = self.at(index) {
            visit(index);
            if target == value {
                break;
            }
            index = if target < value {
                2 * index + 1
            } else {
                2 * index + 2
            };
        }
        index
    }

    pub(super) fn insert(&self, value: f64) -> Self {
        let index = self.search_slot(value, |_| {});
        let mut result = self.clone();
        if index < TREE_SLOTS && self.at(index).is_none() {
            if result.tree.len() <= index {
                result.tree.resize(index + 1, None);
            }
            result.tree[index] = Some(value);
        }
        result
    }

    pub(super) fn remove(&self, value: f64) -> Self {
        let index = self.search_slot(value, |_| {});
        if self.at(index) != Some(value) {
            return self.clone();
        }
        let mut result = self.clone();
        let left = 2 * index + 1;
        let right = left + 1;
        if self.at(left).is_some() && self.at(right).is_some() {
            let mut successor = right;
            while self.at(2 * successor + 1).is_some() {
                successor = 2 * successor + 1;
            }
            result.tree[index] = self.at(successor);
            self.move_subtree(&mut result, 2 * successor + 2, successor);
        } else {
            let origin = if self.at(left).is_some() { left } else { right };
            self.move_subtree(&mut result, origin, index);
        }
        while result.tree.last() == Some(&None) {
            result.tree.pop();
        }
        result
    }

    fn move_subtree(&self, result: &mut Self, from: usize, to: usize) {
        let Some(slot) = result.tree.get_mut(to) else {
            return;
        };
        *slot = self.at(from);
        self.move_subtree(result, 2 * from + 1, 2 * to + 1);
        self.move_subtree(result, 2 * from + 2, 2 * to + 2);
    }
}
