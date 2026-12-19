interface Props {
  message: string;
}

export default function ErrorMessage({ message }: Props) {
  return (
    <div className="alert" role="alert">
      <i className="bi bi-exclamation-triangle" aria-hidden="true" />
      <span>{message}</span>
    </div>
  );
}
