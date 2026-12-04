use std::path::Path;

use crate::error::AppError;

#[derive(Clone, Copy, Debug)]
pub enum FilePolicy {
    ProfileImage,
    StudentIdCard,
    H2Form,
    EventProposalPdf,
    EventChiefGuestPdf,
    EventBillPdf,
    EventReportPdf,
    DiscoProcessPdf,
    PaymentScreenshot,
    LostAndFoundImage,
    Certificate,
    ElectionNominationDocument,
    OverallBestPerformerProofPdf,
    PorDocumentPdf,
    SignatureImage,
    InsurancePdf,
    DiningRebateFormTemplate,
    DiningRebateForm,
    DiningBioPhoto,
    FormUpload,
    DiningPaymentProof,
}

#[derive(Clone, Debug)]
pub struct PolicySpec {
    pub key: &'static str,
    pub max_size_bytes: usize,
    pub allow_images: bool,
    pub allow_pdf: bool,
    /// Office documents (Word, Excel, PowerPoint), detected by content.
    pub allow_documents: bool,
}

impl FilePolicy {
    pub fn parse(value: &str) -> Result<Self, AppError> {
        match value {
            "profile-image" => Ok(Self::ProfileImage),
            "student-id-card" => Ok(Self::StudentIdCard),
            "h2-form" => Ok(Self::H2Form),
            "event-proposal-pdf" => Ok(Self::EventProposalPdf),
            "event-chief-guest-pdf" => Ok(Self::EventChiefGuestPdf),
            "event-bill-pdf" => Ok(Self::EventBillPdf),
            "event-report-pdf" => Ok(Self::EventReportPdf),
            "disco-process-pdf" => Ok(Self::DiscoProcessPdf),
            "payment-screenshot" => Ok(Self::PaymentScreenshot),
            "lost-and-found-image" => Ok(Self::LostAndFoundImage),
            "certificate" => Ok(Self::Certificate),
            "election-nomination-document" => Ok(Self::ElectionNominationDocument),
            "overall-best-performer-proof-pdf" => Ok(Self::OverallBestPerformerProofPdf),
            "por-document-pdf" => Ok(Self::PorDocumentPdf),
            "signature-image" => Ok(Self::SignatureImage),
            "insurance-pdf" => Ok(Self::InsurancePdf),
            "dining-rebate-form-template" => Ok(Self::DiningRebateFormTemplate),
            "dining-rebate-form" => Ok(Self::DiningRebateForm),
            "dining-bio-photo" => Ok(Self::DiningBioPhoto),
            "form-upload" => Ok(Self::FormUpload),
            "dining-payment-proof" => Ok(Self::DiningPaymentProof),
            _ => Err(AppError::bad_request("Unknown upload policy")),
        }
    }

    pub fn spec(&self) -> PolicySpec {
        match self {
            Self::ProfileImage => PolicySpec { key: "profile-images", max_size_bytes: 500 * 1024, allow_images: true, allow_pdf: false, allow_documents: false },
            Self::StudentIdCard => PolicySpec { key: "student-id-cards", max_size_bytes: 1024 * 1024, allow_images: true, allow_pdf: false, allow_documents: false },
            Self::H2Form => PolicySpec { key: "h2-forms", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::EventProposalPdf => PolicySpec { key: "event-proposal-docs", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::EventChiefGuestPdf => PolicySpec { key: "event-chief-guest-docs", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::EventBillPdf => PolicySpec { key: "event-bill-docs", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::EventReportPdf => PolicySpec { key: "event-report-docs", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::DiscoProcessPdf => PolicySpec { key: "disco-process-docs", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::PaymentScreenshot => PolicySpec { key: "payment-screenshots", max_size_bytes: 5 * 1024 * 1024, allow_images: true, allow_pdf: false, allow_documents: false },
            Self::LostAndFoundImage => PolicySpec { key: "lost-and-found", max_size_bytes: 5 * 1024 * 1024, allow_images: true, allow_pdf: false, allow_documents: false },
            Self::Certificate => PolicySpec { key: "certificates", max_size_bytes: 10 * 1024 * 1024, allow_images: true, allow_pdf: true, allow_documents: false },
            Self::ElectionNominationDocument => PolicySpec { key: "election-nomination-docs", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::OverallBestPerformerProofPdf => PolicySpec { key: "overall-best-performer-proofs", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::PorDocumentPdf => PolicySpec { key: "por-documents", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::SignatureImage => PolicySpec { key: "signature-images", max_size_bytes: 256 * 1024, allow_images: true, allow_pdf: false, allow_documents: false },
            Self::InsurancePdf => PolicySpec { key: "insurance-docs", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::DiningRebateFormTemplate => PolicySpec { key: "dining-rebate-form-templates", max_size_bytes: 10 * 1024 * 1024, allow_images: false, allow_pdf: true, allow_documents: false },
            Self::DiningRebateForm => PolicySpec { key: "dining-rebate-forms", max_size_bytes: 10 * 1024 * 1024, allow_images: true, allow_pdf: true, allow_documents: false },
            // Face-scanner bio photos: JPEG/PNG only (see validate_content_type).
            Self::DiningBioPhoto => PolicySpec { key: "dining-bio-photos", max_size_bytes: 5 * 1024 * 1024, allow_images: true, allow_pdf: false, allow_documents: false },
            // Student Affairs forms: each question picks which of these it accepts.
            Self::FormUpload => PolicySpec { key: "form-uploads", max_size_bytes: 10 * 1024 * 1024, allow_images: true, allow_pdf: true, allow_documents: true },
            // Dining "Pay and Eat": the student's payment screenshot or PDF receipt.
            Self::DiningPaymentProof => PolicySpec { key: "dining-payment-proofs", max_size_bytes: 10 * 1024 * 1024, allow_images: true, allow_pdf: true, allow_documents: false },
        }
    }
}

pub fn extension_for(content_type: &str, original_name: &str) -> String {
    match content_type {
        "application/pdf" => "pdf".to_string(),
        "image/png" => "png".to_string(),
        "image/jpeg" => "jpg".to_string(),
        "image/webp" => "webp".to_string(),
        "image/gif" => "gif".to_string(),
        _ => Path::new(original_name)
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("bin")
            .to_string(),
    }
}
