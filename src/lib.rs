#![forbid(unsafe_code)]
//! SigmaOS Statsmodels integration: statistical model lifecycle management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StatsmodelsError {
    #[error("model not found: {0}")]
    ModelNotFound(String),
    #[error("not fitted: {0}")]
    NotFitted(String),
    #[error("invalid formula: {0}")]
    InvalidFormula(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ModelFamily {
    OLS,
    Logit,
    Probit,
    GLM,
    ARIMA,
    VAR,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ModelState {
    Specified,
    Fitted,
    Summarized,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsModel {
    pub name: String,
    pub formula: String,
    pub family: ModelFamily,
    pub state: ModelState,
    pub rsquared: Option<f64>,
    pub pvalue: Option<f64>,
}
impl StatsModel {
    pub fn new(name: &str, formula: &str, family: ModelFamily) -> Result<Self, StatsmodelsError> {
        if !formula.contains('~') {
            return Err(StatsmodelsError::InvalidFormula(format!(
                "formula must contain '~': {}",
                formula
            )));
        }
        Ok(Self {
            name: name.into(),
            formula: formula.into(),
            family,
            state: ModelState::Specified,
            rsquared: None,
            pvalue: None,
        })
    }
    pub fn fit(&mut self, rsquared: f64, pvalue: f64) {
        self.rsquared = Some(rsquared);
        self.pvalue = Some(pvalue);
        self.state = ModelState::Fitted;
    }
    pub fn is_significant(&self, alpha: f64) -> Option<bool> {
        self.pvalue.map(|p| p < alpha)
    }
}

pub struct StatsmodelsManager {
    models: Vec<StatsModel>,
}
impl StatsmodelsManager {
    pub fn new() -> Self {
        Self { models: vec![] }
    }
    pub fn add_model(&mut self, m: StatsModel) {
        self.models.push(m);
    }
    pub fn get_model(&self, name: &str) -> Result<&StatsModel, StatsmodelsError> {
        self.models
            .iter()
            .find(|m| m.name == name)
            .ok_or_else(|| StatsmodelsError::ModelNotFound(name.into()))
    }
    pub fn significant_models(&self, alpha: f64) -> Vec<&StatsModel> {
        self.models
            .iter()
            .filter(|m| m.is_significant(alpha) == Some(true))
            .collect()
    }
}
impl Default for StatsmodelsManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_fit_ols_model_aaa() {
        // Arrange
        let mut mgr = StatsmodelsManager::new();
        let mut m = StatsModel::new(
            "salary_model",
            "salary ~ education + experience",
            ModelFamily::OLS,
        )
        .unwrap();
        // Act
        m.fit(0.72, 0.001);
        mgr.add_model(m);
        // Assert
        assert_eq!(
            mgr.get_model("salary_model").unwrap().state,
            ModelState::Fitted
        );
        assert_eq!(mgr.significant_models(0.05).len(), 1);
    }
    #[test]
    fn test_significance_check_aaa() {
        // Arrange
        let mut m = StatsModel::new("test_model", "y ~ x", ModelFamily::Logit).unwrap();
        m.fit(0.65, 0.12); // p=0.12 > 0.05
                           // Act
        let sig = m.is_significant(0.05);
        // Assert
        assert_eq!(sig, Some(false));
    }
    #[test]
    fn test_invalid_formula_aaa() {
        // Arrange / Act
        let result = StatsModel::new("bad", "y = x + z", ModelFamily::GLM);
        // Assert
        assert!(matches!(result, Err(StatsmodelsError::InvalidFormula(_))));
    }
    #[test]
    fn test_model_not_found_aaa() {
        // Arrange
        let mgr = StatsmodelsManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.get_model("x"),
            Err(StatsmodelsError::ModelNotFound(_))
        ));
    }

    #[test]
    fn test_model_state_and_fit_values_aaa() {
        // Arrange
        let mut m = StatsModel::new("m1", "y ~ x1 + x2", ModelFamily::OLS).unwrap();
        // Act
        m.fit(0.8, 0.01);
        // Assert
        assert_eq!(m.state, ModelState::Fitted);
        assert_eq!(m.rsquared, Some(0.8));
        assert_eq!(m.pvalue, Some(0.01));
    }

    #[test]
    fn test_is_significant_none_before_fit_aaa() {
        // Arrange / Act
        let m = StatsModel::new("m2", "y ~ x", ModelFamily::Probit).unwrap();
        // Assert
        assert_eq!(m.is_significant(0.05), None);
    }

    #[test]
    fn test_significant_models_filters_correctly_aaa() {
        // Arrange
        let mut mgr = StatsmodelsManager::new();
        let mut sig = StatsModel::new("sig", "y ~ x", ModelFamily::OLS).unwrap();
        sig.fit(0.9, 0.001);
        let mut nonsig = StatsModel::new("nonsig", "y ~ z", ModelFamily::Logit).unwrap();
        nonsig.fit(0.5, 0.5);
        mgr.add_model(sig);
        mgr.add_model(nonsig);
        // Act / Assert
        assert_eq!(mgr.significant_models(0.05).len(), 1);
        assert_eq!(mgr.significant_models(0.05)[0].name, "sig");
    }

    #[test]
    fn test_model_family_values_aaa() {
        // Arrange / Assert
        assert_eq!(ModelFamily::ARIMA, ModelFamily::ARIMA);
        assert_ne!(ModelFamily::OLS, ModelFamily::VAR);
    }
}
