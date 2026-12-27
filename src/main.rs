use nonprofit_multipart_service::{plan_upload, MediaUpload};

fn main() {
    let media = MediaUpload {
        donor_receipt_id: "receipt-demo-01".into(),
        object_key: "campaign-reporting/receipt-demo-01.mp4".into(),
        content_type: "video/mp4".into(),
        bytes: 17 * 1024 * 1024,
    };
    let plan = plan_upload(&media).expect("the demo media is valid");
    println!("{} parts at {} bytes each", plan.part_count, plan.part_size);
    println!("set INFRAI_API_KEY, create the bucket, then call the async client workflow");
}

