#![forbid(unsafe_code)]

use crate::core_domain::{DomainError, DomainResult};
use super::{HardwareProfile, HardwareAssessment};

/// Ошибки детекции оборудования
#[derive(Debug)]
pub enum HardwareDetectionError {
    DetectionFailed(String),
    InvalidProfile(String),
}

impl From<HardwareDetectionError> for DomainError {
    fn from(value: HardwareDetectionError) -> Self {
        match value {
            HardwareDetectionError::DetectionFailed(e) => {
                DomainError::ExternalError(format!("Hardware detection failed: {}", e))
            }
            HardwareDetectionError::InvalidProfile(e) => {
                DomainError::ValidationError(e)
            }
        }
    }
}

/// Контракт детектора аппаратного профиля.
/// Реализуется в инфраструктурном слое.
pub trait HardwareDetector: Send + Sync {
    fn detect(&self) -> Result<HardwareProfile, HardwareDetectionError>;
}

/// Доменный сервис обработки детекции
pub struct HardwareService<D: HardwareDetector> {
    detector: D,
}

impl<D: HardwareDetector> HardwareService<D> {
    pub fn new(detector: D) -> Self {
        Self { detector }
    }

    /// Выполнить детекцию и вернуть валидированный профиль
    pub fn detect_profile(&self) -> DomainResult<HardwareProfile> {
        let profile = self.detector.detect()?;

        profile.validate()
            .map_err(|e| HardwareDetectionError::InvalidProfile(format!("{:?}", e)))?;

        Ok(profile)
    }

    /// Выполнить детекцию и сразу получить оценку
    pub fn detect_and_assess(&self) -> DomainResult<HardwareAssessment> {
        let profile = self.detect_profile()?;
        profile.assess()
    }
}